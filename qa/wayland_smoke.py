"""Capture native GPUI frames on a private Linux software Wayland display.

Requires Python 3.11+, xkbcli, the core Wayland and xdg-shell protocol XML,
and a Vulkan ICD with Wayland shared-memory presentation (e.g. SwiftShader).
"""

import argparse
import csv
import io
import array
from collections import deque
import mmap
import os
import re
from pathlib import Path
import socket
import signal
import struct
import subprocess
import tempfile
import time
from xml.etree import ElementTree

GLOBALS = [
    ("wl_compositor", 6), ("wl_seat", 8), ("wl_output", 4),
    ("xdg_wm_base", 5), ("wl_shm", 1), ("wl_data_device_manager", 3),
]
KEYS = {"f5": 63, "f9": 67, "f6": 64, "f8": 66, "f10": 68, "d": 32, "home": 102, "end": 107, "pagedown": 109, "pageup": 104, "tab": 15, "f1": 59, "f2": 60, "left": 105, "right": 106, "h": 35, "r": 19, "esc": 1, "+": 13,
        "-": 12, "space": 57, "l": 38, "down": 108, "up": 103, "enter": 28, "i": 23,
        "p": 25, "k": 37, "v": 47, "c": 46, "g": 34, "e": 18, "t": 20, "backspace": 14, "s": 31, "b": 48}
CHORDS = {"desk": (29, 4, 2), "easel": (29, 4, 3), "sketchbook": (29, 4, 4), "flat-file": (29, 4, 4), "bench": (29, 4, 5),
          "alt-f": (56, 8, 33), "alt-t": (56, 8, 20), "alt-c": (56, 8, 46), "quit": (29, 4, 16), "selectall": (29, 4, 30), "save": (29, 4, 28),
          "shift-k": (42, 1, 37), "shift-tab": (42, 1, 15), "larger": (29, 4, 13), "smaller": (29, 4, 12), "normal-type": (29, 4, 11)}
TYPING = {key: start + index for start, row in
          [(2, "1234567890-="), (16, "qwertyuiop"), (30, "asdfghjkl"), (44, "zxcvbnm,./")]
          for index, key in enumerate(row)}
TYPING[" "] = 57
PROTOCOLS = ["/usr/share/wayland/wayland.xml",
             "/usr/share/wayland-protocols/stable/xdg-shell/xdg-shell.xml"]


def uint(value):
    return struct.pack("I", value & 0xffffffff)


def padded(data):
    return uint(len(data)) + data + bytes(-len(data) % 4)


class Display:
    """Serve the small set of Wayland requests used by a single SHM client."""

    def __init__(self, channel, keymap, frames, size, grayscale=False):
        self.size = size
        self.channel = channel
        self.keymap = keymap
        self.directory = frames
        self.grayscale = grayscale
        self.protocol = {
            iface.get("name"): iface for path in PROTOCOLS
            for iface in ElementTree.parse(path).findall("interface")
        }
        self.objects = {1: "wl_display"}
        self.received_fds = deque()
        self.stream = bytearray()
        self.pools = {}
        self.buffers = {}
        self.attachments = {}
        self.callbacks = {}
        self.xdg_surfaces = {}
        self.toplevels = {}
        self.configured = set()
        self.pointer = None
        self.keyboard = None
        self.data_device = None
        self.offer_paths = {}
        self.next_offer = 0xff000000  # Wayland server-created object IDs
        self.window = None
        self.frame = None
        self.window_frames = {}
        self.frame_count = 0
        self.serial = 0
        self.key_batch = None

    def emit(self, obj, name, *values):
        events = self.protocol[self.objects[obj]].findall("event")
        opcode = next(i for i, event in enumerate(events) if event.get("name") == name)
        payload = bytearray()
        descriptors = array.array("i")
        for arg, value in zip(events[opcode].findall("arg"), values, strict=True):
            match arg.get("type"):
                case "fd":
                    descriptors.append(value)
                case "string":
                    payload += padded(value.encode() + b"\0")
                case "array":
                    payload += padded(value)
                case _:
                    payload += uint(value)
        message = uint(obj) + uint((len(payload) + 8) << 16 | opcode) + payload
        if self.key_batch is not None and not descriptors:
            self.key_batch.extend(message)
            return
        ancillary = [(socket.SOL_SOCKET, socket.SCM_RIGHTS, descriptors)] if descriptors else []
        if self.channel.sendmsg([message], ancillary) != len(message):
            raise RuntimeError("short write to the local display")

    def remove(self, obj):
        self.emit(1, "delete_id", obj)
        del self.objects[obj]

    def decode(self, request, data):
        offset = 0
        values = []
        for arg in request.findall("arg"):
            kind = arg.get("type")
            if kind == "fd":
                values.append(self.received_fds.popleft())
                continue
            # Registry.bind contains a dynamic interface name and version.
            types = ["string", "uint", kind] if kind == "new_id" and not arg.get("interface") else [kind]
            for typ in types:
                number, = struct.unpack_from("I", data, offset)
                offset += 4
                if typ in ("string", "array"):
                    raw = data[offset:offset + number]
                    values.append(raw[:-1].decode() if typ == "string" else raw)
                    offset += (number + 3) & ~3
                else:
                    if typ == "new_id":
                        self.objects[number] = arg.get("interface") or values[-2]
                    values.append(number)
        return values

    def bind(self, name, version, obj):
        if name == "wl_output":
            self.emit(obj, "geometry", 0, 0, 300, 200, 0, "Local", "Studio test", 0)
            self.emit(obj, "mode", 3, 1152, 800, 60000)
            if version >= 4:
                self.emit(obj, "name", "studio")
            if version >= 2:
                self.emit(obj, "scale", 1)
                self.emit(obj, "done")
        if name == "wl_seat":
            self.emit(obj, "capabilities", 3)
            if version >= 2:
                self.emit(obj, "name", "test keyboard")
        if name == "wl_shm":
            for format_code in (0, 1):
                self.emit(obj, "format", format_code)

    def dispatch(self, obj, opcode, data):
        interface = self.objects[obj]
        request = self.protocol[interface].findall("request")[opcode]
        args = self.decode(request, data)
        match interface, request.get("name"):
            case "wl_display", "get_registry":
                for index, (name, version) in enumerate(GLOBALS, start=1):
                    self.emit(args[0], "global", index, name, version)
            case "wl_display", "sync":
                self.emit(args[0], "done", 1)
                self.remove(args[0])
            case "wl_registry", "bind":
                self.bind(*args[1:])
            case "wl_seat", "get_pointer":
                self.pointer = args[0]
            case "wl_seat", "get_keyboard":
                self.keyboard = args[0]
                self.emit(self.keyboard, "keymap", 1, self.keymap.fileno(), self.keymap.tell())
                self.emit(self.keyboard, "repeat_info", 25, 600)
            case "wl_data_device_manager", "get_data_device":
                self.data_device = args[0]
            case "wl_data_offer", "receive":
                mime_type, fd = args
                with os.fdopen(fd, "wb") as target:
                    if mime_type == "text/uri-list":
                        target.write((self.offer_paths[obj].as_uri() + "\r\n").encode())
            case "wl_data_offer", "destroy":
                self.offer_paths.pop(obj, None)
                del self.objects[obj]
            case "wl_shm", "create_pool":
                self.pools[args[0]] = args[1]
            case "wl_shm_pool", "create_buffer":
                self.buffers[args[0]] = (os.dup(self.pools[obj]), *args[1:])
            case "wl_shm_pool", "destroy":
                os.close(self.pools.pop(obj))
                self.remove(obj)
            case "wl_buffer", "destroy":
                os.close(self.buffers.pop(obj)[0])
                self.remove(obj)
            case "xdg_wm_base", "get_xdg_surface":
                self.xdg_surfaces[args[1]] = args[0]
            case "xdg_surface", "get_toplevel":
                self.toplevels[obj] = args[0]
            case "xdg_toplevel", "set_fullscreen" | "unset_fullscreen":
                xdg = next(x for x, top in self.toplevels.items() if top == obj)
                self.serial += 1
                fullscreen = request.get("name") == "set_fullscreen"
                self.emit(obj, "configure", *self.size, uint(2) if fullscreen else b"")
                self.emit(xdg, "configure", self.serial)
            case "wl_surface", "destroy":
                xdg = self.xdg_surfaces.pop(obj, None)
                self.configured.discard(xdg)
                self.toplevels.pop(xdg, None)
                self.window_frames.pop(obj, None)
                self.window = next(reversed(self.window_frames), None)
                self.frame = self.window_frames.get(self.window)
                self.remove(obj)
            case "wl_surface", "attach":
                self.attachments[obj] = args[0]
            case "wl_surface", "frame":
                self.callbacks.setdefault(obj, []).append(args[0])
            case "wl_surface", "commit":
                self.commit(obj)
            case _ if request.get("type") == "destructor":
                self.remove(obj)

    def commit(self, surface):
        xdg = self.xdg_surfaces.get(surface)
        top = self.toplevels.get(xdg)
        if top and xdg not in self.configured:
            self.emit(top, "configure", *self.size, b"")
            self.emit(xdg, "configure", 1)
            self.configured.add(xdg)
        for callback in self.callbacks.pop(surface, []):
            self.emit(callback, "done", int(time.monotonic() * 1000))
            self.remove(callback)
        buffer = self.attachments.pop(surface, None)
        if top and buffer:
            fd, offset, width, height, stride, fmt = self.buffers[buffer]
            if fmt not in (0, 1) or width < 1 or height < 1:
                raise ValueError("expected an ARGB/XRGB software frame")
            with mmap.mmap(fd, 0, access=mmap.ACCESS_READ) as source:
                frame = bytearray(f"P6\n{width} {height}\n255\n".encode())
                for y in range(height):
                    start = offset + y * stride
                    row = source[start:start + width * 4]
                    rgb = bytearray(width * 3)
                    rgb[0::3], rgb[1::3], rgb[2::3] = row[2::4], row[1::4], row[0::4]
                    frame.extend(rgb)
                # Keep the latest mapped tool in front when the desk underneath repaints.
                self.window_frames[surface] = frame
                self.window = next(reversed(self.window_frames))
                self.frame = self.window_frames[self.window]
            self.frame_count += 1
            self.emit(buffer, "release")

    def receive(self):
        chunk, controls, _, _ = self.channel.recvmsg(65536, socket.CMSG_SPACE(4096))
        if not chunk:
            return False
        self.stream.extend(chunk)
        for _, kind, data in controls:
            if kind == socket.SCM_RIGHTS:
                descriptors = array.array("i")
                descriptors.frombytes(data)
                self.received_fds.extend(descriptors)
        while len(self.stream) >= 8:
            obj, header = struct.unpack_from("II", self.stream)
            length = header >> 16
            if len(self.stream) < length:
                break
            self.dispatch(obj, header & 0xffff, self.stream[8:length])
            del self.stream[:length]
        return True

    def capture(self, index, previous):
        label = "typed" if previous.startswith("type=") else previous
        if previous.startswith("holdfile@"):
            label = "held-file"
        path = self.directory / f"{index:02}-{label}.ppm"
        path.write_bytes(self.frame)
        if self.grayscale:
            subprocess.run(["magick", path, "-colorspace", "Gray", path.with_suffix(".gray.png")], check=True)

    def text_position(self, description):
        """Find a visible label from the actual rendered pixels for optional pointer tests."""
        label, _, ordinal = description.partition("#")
        occurrence = int(ordinal or "1")
        output = subprocess.run(["tesseract", "stdin", "stdout", "tsv"], input=self.frame,
                                stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, check=True)
        words = list(csv.DictReader(io.StringIO(output.stdout.decode()), delimiter="\t"))
        words = [w for w in words if w["level"] == "5"]
        wanted = re.sub(r"[^a-z0-9]", "", label.lower())
        found = []
        for index, first in enumerate(words):
            content = ""
            for last in words[index:index+8]:
                if last["line_num"] != first["line_num"] or last["block_num"] != first["block_num"]:
                    break
                content += re.sub(r"[^a-z0-9]", "", last["text"].lower())
                if content == wanted:
                    x = (int(first["left"])+int(last["left"])+int(last["width"]))//2
                    y = int(first["top"])+int(first["height"])//2
                    found.append((x,y))
                    break
                if not wanted.startswith(content):
                    break
        return found[occurrence-1] if len(found) >= occurrence else None

    def shows_text(self, label):
        output = subprocess.run(["tesseract", "stdin", "stdout"], input=self.frame,
                                stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, check=True)
        normalize = lambda value: re.sub(r"[^a-z0-9]", "", value.lower())
        return normalize(label) in normalize(output.stdout.decode())

    def key(self, name):
        self.serial += 10
        now = int(time.monotonic() * 1000)
        if name == "wait":
            return
        if name == "hints-down":
            self.emit(self.keyboard, "enter", self.serial, self.window, b"")
            self.emit(self.keyboard, "key", self.serial + 1, now, 42, 1)
            self.emit(self.keyboard, "modifiers", self.serial + 2, 1, 0, 0, 0)
            self.emit(self.keyboard, "key", self.serial + 3, now, 53, 1)
            return
        if name == "hints-up":
            self.emit(self.keyboard, "key", self.serial + 4, now, 53, 0)
            self.emit(self.keyboard, "key", self.serial + 5, now, 42, 0)
            self.emit(self.keyboard, "modifiers", self.serial + 6, 0, 0, 0, 0)
            return
        if name.startswith("holdfile@"):
            coords, path = name.removeprefix("holdfile@").split("=", 1)
            x, y = map(int, coords.split(","))
            if self.data_device is None:
                raise RuntimeError("studio has no Wayland data device for file drops")
            offer = self.next_offer
            self.next_offer += 1
            self.objects[offer] = "wl_data_offer"
            self.offer_paths[offer] = Path(path).resolve(strict=True)
            self.emit(self.data_device, "data_offer", offer)
            self.emit(offer, "offer", "text/uri-list")
            self.emit(offer, "source_actions", 1)
            self.emit(offer, "action", 1)
            self.emit(self.data_device, "enter", self.serial, self.window, x*256, y*256, offer)
            return
        if name == "dropfile":
            self.emit(self.data_device, "drop")
            self.emit(self.data_device, "leave")
            return
        if name.startswith(("press@", "move@", "release@", "click@")):
            action, coords = name.split("@")
            x, y = map(int, coords.split(","))
            if action in ("click", "press"):
                self.emit(self.pointer, "enter", self.serial, self.window, x * 256, y * 256)
            self.emit(self.pointer, "motion", now, x * 256, y * 256)
            if action in ("click", "press"):
                self.emit(self.pointer, "button", self.serial + 1, now, 272, 1)
            if action == "click":
                self.emit(self.pointer, "frame")
            if action in ("click", "release"):
                self.emit(self.pointer, "button", self.serial + 2, now + 20, 272, 0)
            self.emit(self.pointer, "frame")
            return
        self.emit(self.keyboard, "enter", self.serial, self.window, b"")
        if name.startswith("type="):
            self.key_batch = bytearray()
            for n, char in enumerate(name.removeprefix("type=")):
                code = TYPING[char]
                self.emit(self.keyboard, "key", self.serial + 3, now + 2*n, code, 1)
                self.emit(self.keyboard, "key", self.serial + 4, now + 2*n+1, code, 0)
            message = self.key_batch
            self.key_batch = None
            if self.channel.sendmsg([message]) != len(message):
                raise RuntimeError("short keyboard write")
            return
        if name in CHORDS:
            modifier, mask, code = CHORDS[name]
            self.emit(self.keyboard, "key", self.serial + 1, now, modifier, 1)
            self.emit(self.keyboard, "modifiers", self.serial + 2, mask, 0, 0, 0)
        else:
            code = KEYS[name]
        self.emit(self.keyboard, "key", self.serial + 3, now, code, 1)
        self.emit(self.keyboard, "key", self.serial + 4, now, code, 0)
        if name in CHORDS and name != "quit":
            self.emit(self.keyboard, "key", self.serial + 5, now, modifier, 0)
            self.emit(self.keyboard, "modifiers", self.serial + 6, 0, 0, 0, 0)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("--icd", type=Path, required=True, help="software Vulkan ICD manifest")
    parser.add_argument("--frames", type=Path, required=True, help="new directory for PPM screenshots")
    parser.add_argument("--grayscale", action="store_true", help="also save each state as a grayscale PNG (requires ImageMagick)")
    parser.add_argument("--interrupt", action="store_true", help="end the test with SIGKILL to exercise recovery")
    parser.add_argument("--size", default="980x720", help="window size in pixels")
    parser.add_argument("--data", type=Path, help="reuse this isolated learner data directory across runs")
    parser.add_argument("keys", nargs="*", help="keys, pointer inputs at @X,Y or holdfile@X,Y=PATH then dropfile before Ctrl-Q")
    args = parser.parse_intermixed_args()
    for key in args.keys:
        if key == "dropfile" or re.fullmatch(r"holdfile@[0-9]+,[0-9]+=.+", key):
            continue
        if key.startswith("expect=") and re.fullmatch(r"[A-Za-z0-9 -]+", key[7:]):
            continue
        if key.startswith("clicktext=") and re.fullmatch(r"[A-Za-z0-9 -]+(#[1-9][0-9]*)?", key[10:]):
            continue
        if key.startswith("type=") and all(char in TYPING for char in key[5:]):
            continue
        if key not in ("wait", "hints-down", "hints-up") and key not in CHORDS and key not in KEYS and not re.fullmatch(r"(?:click|press|move|release)@[0-9]+,[0-9]+", key):
            parser.error(f"Unknown input {key}")
    if not re.fullmatch(r"[1-9][0-9]{1,3}x[1-9][0-9]{1,3}", args.size):
        parser.error("Specify --size as WIDTHxHEIGHT")
    size = tuple(map(int, args.size.split("x")))
    args.frames.mkdir(parents=True, exist_ok=False)
    with tempfile.TemporaryDirectory() as runtime, tempfile.TemporaryFile() as keymap, tempfile.TemporaryDirectory() as data:
        keymap.write(subprocess.check_output(["xkbcli", "compile-keymap", "--layout", "us"]) + b"\0")
        keymap.flush()
        server, client = socket.socketpair()
        with server, client:
            display = Display(server, keymap, args.frames, size, args.grayscale)
            env = dict(os.environ, WAYLAND_DISPLAY="studio-test", WAYLAND_SOCKET=str(client.fileno()),
                       XDG_RUNTIME_DIR=runtime, XDG_DATA_HOME=str(args.data.resolve()) if args.data else data,
                       XDG_CONFIG_HOME=str((args.data.resolve() if args.data else Path(data)) / "config"),
                       VK_DRIVER_FILES=str(args.icd.resolve(strict=True)))
            server.settimeout(.05)
            with subprocess.Popen([args.binary.resolve(strict=True)], env=env, pass_fds=[client.fileno()]) as app:
                client.close()
                keys = deque([*args.keys, "interrupt" if args.interrupt else "quit"])
                previous = "desk"
                index = 0
                next_key = time.monotonic() + 0.5
                deadline = time.monotonic() + 20 + len(keys) + 2 * keys.count("wait")
                try:
                    while app.poll() is None and time.monotonic() < deadline:
                        try:
                            if not display.receive():
                                break
                        except TimeoutError:
                            pass
                        except (BrokenPipeError, ConnectionResetError):
                            break
                        if keys and display.keyboard and display.frame and time.monotonic() >= next_key:
                            action = keys[0]
                            if action.startswith("expect="):
                                if not display.shows_text(action[7:]):
                                    display.capture(index, "failed-expectation")
                                    raise RuntimeError(f"Rendered window did not show {action[7:]!r}")
                                action = "wait"
                            if action.startswith("clicktext="):
                                coords = display.text_position(action[10:])
                                if not coords:
                                    next_key = time.monotonic() + .25
                                    continue
                                action = f"click@{coords[0]},{coords[1]}"
                            display.capture(index, previous)
                            previous = keys.popleft()
                            if previous == "interrupt":
                                app.kill()
                            else:
                                server.settimeout(3)
                                display.key(action)
                                server.settimeout(.05)
                            next_key = time.monotonic() + (2 if previous == "wait" else 0.5)
                            index += 1
                    expected = -signal.SIGKILL if args.interrupt else 0
                    if keys or not display.frame_count or app.wait(timeout=3) != expected:
                        raise RuntimeError("studio did not render and quit cleanly")
                finally:
                    if app.poll() is None:
                        app.terminate()
        ending = "process interrupted" if args.interrupt else "Ctrl-Q exited successfully"
        print(f"Captured {index} window states; {ending}.")


if __name__ == "__main__":
    main()
