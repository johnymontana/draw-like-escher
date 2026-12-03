// axprobe: read and drive the macOS accessibility tree of ONE process that the
// caller started, using only the AXUIElement API. It never posts keyboard or
// mouse events and never touches any other process.
//
// Build: swiftc -O -o axprobe axprobe.swift -framework ApplicationServices -framework AppKit
// Usage: axprobe <pid> <outdir> step [step ...]
//   observe-app-only   the same, registered on the application element only
//   observe-window-only  the same, registered on the window elements only
//   observe            start an AXObserver on the application and window elements; every
//                      notification from then on is logged with a timestamp
//   dump:<name>        write <outdir>/<name>.json (full tree) and <name>.txt
//   press:<label>      AXPress the first element whose title, description or
//                      value equals <label> and which offers AXPress
//   set:<label>=<val>  set kAXValueAttribute on the first element whose title,
//                      description, placeholder or linked title equals <label>
//   focus:<label>      set kAXFocusedAttribute = true on that element
//   find:<text>        log every element whose title, description or value
//                      contains <text>
//   wait:<ms>          run the run loop (delivers notifications) for <ms>
//   mark:<text>        write a marker line into the event log
//   front / hide       set AXFrontmost / AXHidden on the target application
//   unhide             set AXHidden = false on the target application
// The event log is written to <outdir>/<first dump name or "run">.events.log and
// also printed to stdout.

import AppKit
import ApplicationServices
import Foundation

setvbuf(stdout, nil, _IOLBF, 0)

let args = CommandLine.arguments
guard args.count >= 4, let pid = pid_t(args[1]) else {
    FileHandle.standardError.write("usage: axprobe <pid> <outdir> step [step ...]\n".data(using: .utf8)!)
    exit(2)
}
let outdir = URL(fileURLWithPath: args[2])
try? FileManager.default.createDirectory(at: outdir, withIntermediateDirectories: true)
let steps = Array(args[3...])

let t0 = Date()
var logLines: [String] = []
func log(_ s: String) {
    let line = String(format: "%8.3f ", Date().timeIntervalSince(t0)) + s
    print(line)
    logLines.append(line)
}

log("AXIsProcessTrusted=\(AXIsProcessTrusted()) pid=\(pid)")
guard let app = NSRunningApplication(processIdentifier: pid) else {
    log("no running application with pid \(pid)")
    exit(3)
}
log("target bundle=\(app.bundleIdentifier ?? "-") name=\(app.localizedName ?? "-") path=\(app.executableURL?.path ?? "-")")

let appEl = AXUIElementCreateApplication(pid)
AXUIElementSetMessagingTimeout(appEl, 3.0)

// MARK: attribute helpers

func attr(_ el: AXUIElement, _ name: String) -> CFTypeRef? {
    var v: CFTypeRef?
    let err = AXUIElementCopyAttributeValue(el, name as CFString, &v)
    return err == .success ? v : nil
}

func attrNames(_ el: AXUIElement) -> [String] {
    var names: CFArray?
    guard AXUIElementCopyAttributeNames(el, &names) == .success, let n = names as? [String] else { return [] }
    return n
}

func actionNames(_ el: AXUIElement) -> [String] {
    var names: CFArray?
    guard AXUIElementCopyActionNames(el, &names) == .success, let n = names as? [String] else { return [] }
    return n
}

func settable(_ el: AXUIElement, _ name: String) -> Bool {
    var b = DarwinBoolean(false)
    return AXUIElementIsAttributeSettable(el, name as CFString, &b) == .success && b.boolValue
}

func str(_ v: CFTypeRef?) -> String? {
    guard let v = v else { return nil }
    if CFGetTypeID(v) == CFStringGetTypeID() { return (v as! String) }
    if CFGetTypeID(v) == CFNumberGetTypeID() { return "\(v as! NSNumber)" }
    if CFGetTypeID(v) == CFBooleanGetTypeID() { return (v as! Bool) ? "true" : "false" }
    if CFGetTypeID(v) == CFAttributedStringGetTypeID() { return (v as! NSAttributedString).string }
    if CFGetTypeID(v) == AXValueGetTypeID() {
        let axv = v as! AXValue
        switch AXValueGetType(axv) {
        case .cgPoint: var p = CGPoint.zero; AXValueGetValue(axv, .cgPoint, &p); return "point(\(Int(p.x)),\(Int(p.y)))"
        case .cgSize: var s = CGSize.zero; AXValueGetValue(axv, .cgSize, &s); return "size(\(Int(s.width)),\(Int(s.height)))"
        case .cfRange: var r = CFRange(); AXValueGetValue(axv, .cfRange, &r); return "range(\(r.location),\(r.length))"
        default: return "axvalue"
        }
    }
    if CFGetTypeID(v) == AXUIElementGetTypeID() { return "<element>" }
    if CFGetTypeID(v) == CFArrayGetTypeID() { return "<array \((v as! [AnyObject]).count)>" }
    return String(describing: v)
}

func bool(_ v: CFTypeRef?) -> Bool? {
    guard let v = v, CFGetTypeID(v) == CFBooleanGetTypeID() else { return nil }
    return (v as! Bool)
}

func children(_ el: AXUIElement) -> [AXUIElement] {
    guard let v = attr(el, kAXChildrenAttribute as String), CFGetTypeID(v) == CFArrayGetTypeID() else { return [] }
    return (v as! [AXUIElement])
}

func linkedTitle(_ el: AXUIElement) -> String? {
    guard let t = attr(el, kAXTitleUIElementAttribute as String), CFGetTypeID(t) == AXUIElementGetTypeID() else { return nil }
    let tel = t as! AXUIElement
    return str(attr(tel, kAXValueAttribute as String)) ?? str(attr(tel, kAXTitleAttribute as String))
}

// The Apple menu holds the user's recent items and account name, not the
// prototype's content: never descend into it, so dumps stay free of personal data.
func isSystemMenu(_ el: AXUIElement) -> Bool {
    str(attr(el, kAXRoleAttribute as String)) == "AXMenuBarItem" && str(attr(el, kAXTitleAttribute as String)) == "Apple"
}

let keyAttrs: [String] = [
    kAXRoleAttribute, kAXSubroleAttribute, kAXRoleDescriptionAttribute, kAXTitleAttribute,
    kAXDescriptionAttribute, kAXValueAttribute, kAXHelpAttribute, kAXPlaceholderValueAttribute,
    kAXIdentifierAttribute, kAXEnabledAttribute, kAXFocusedAttribute, kAXSelectedAttribute,
    kAXExpandedAttribute, kAXPositionAttribute, kAXSizeAttribute, "AXLabel", "AXARIALive",
    "AXDOMIdentifier", "AXRequired", "AXInvalid",
].map { $0 as String }

struct Node {
    var path: String
    var depth: Int
    var props: [String: String]
    var actions: [String]
    var valueSettable: Bool
    var focusedSettable: Bool
    var extraAttrs: [String]
}

func describe(_ el: AXUIElement, path: String, depth: Int, into out: inout [Node], seen: inout Int) {
    seen += 1
    if seen > 5000 { return }
    var props: [String: String] = [:]
    for a in keyAttrs {
        if let s = str(attr(el, a)) { props[a] = s }
    }
    if let lt = linkedTitle(el) { props["AXTitleUIElement.value"] = lt }
    let names = attrNames(el)
    let extras = names.filter { !keyAttrs.contains($0) && $0 != kAXChildrenAttribute as String }
    out.append(Node(path: path, depth: depth, props: props, actions: actionNames(el),
                    valueSettable: settable(el, kAXValueAttribute as String),
                    focusedSettable: settable(el, kAXFocusedAttribute as String),
                    extraAttrs: extras))
    if depth > 60 { return }
    if isSystemMenu(el) { return }
    for (i, c) in children(el).enumerated() {
        describe(c, path: path + "/\(i)", depth: depth + 1, into: &out, seen: &seen)
    }
}

func walk(_ root: AXUIElement) -> [(AXUIElement, String)] {
    var res: [(AXUIElement, String)] = []
    func go(_ el: AXUIElement, _ p: String, _ d: Int) {
        res.append((el, p))
        if d > 60 || res.count > 5000 || isSystemMenu(el) { return }
        for (i, c) in children(el).enumerated() { go(c, p + "/\(i)", d + 1) }
    }
    go(root, "", 0)
    return res
}

func label(_ el: AXUIElement) -> [String] {
    [str(attr(el, kAXTitleAttribute as String)), str(attr(el, kAXDescriptionAttribute as String)),
     str(attr(el, "AXLabel")), linkedTitle(el), str(attr(el, kAXPlaceholderValueAttribute as String))]
        .compactMap { $0 }.filter { !$0.isEmpty }
}

func short(_ el: AXUIElement) -> String {
    let r = str(attr(el, kAXRoleAttribute as String)) ?? "?"
    let l = label(el).first ?? ""
    let v = str(attr(el, kAXValueAttribute as String)) ?? ""
    return "\(r) \"\(l)\"" + (v.isEmpty ? "" : " value=\"\(v.prefix(60))\"")
}

func dump(_ name: String) {
    var nodes: [Node] = []
    var seen = 0
    describe(appEl, path: "", depth: 0, into: &nodes, seen: &seen)
    var json: [[String: Any]] = []
    var txt = ""
    for n in nodes {
        json.append(["path": n.path, "depth": n.depth, "attributes": n.props, "actions": n.actions,
                     "valueSettable": n.valueSettable, "focusedSettable": n.focusedSettable,
                     "otherAttributeNames": n.extraAttrs])
        let p = n.props
        var line = String(repeating: "  ", count: n.depth)
        line += p["AXRole"] ?? "?"
        if let s = p["AXSubrole"] { line += "/\(s)" }
        for (k, short) in [("AXTitle", "title"), ("AXDescription", "desc"), ("AXLabel", "label"),
                           ("AXTitleUIElement.value", "titledBy"), ("AXPlaceholderValue", "placeholder"),
                           ("AXHelp", "help"), ("AXIdentifier", "id")] {
            if let v = p[k], !v.isEmpty { line += " \(short)=\"\(v.prefix(100))\"" }
        }
        if let v = p["AXValue"], !v.isEmpty { line += " value=\"\(v.replacingOccurrences(of: "\n", with: " ").prefix(100))\"" }
        line += " enabled=\(p["AXEnabled"] ?? "-") focused=\(p["AXFocused"] ?? "-")"
        if n.valueSettable { line += " valueSettable" }
        let acts = n.actions.filter { $0 != "AXShowMenu" && $0 != "AXScrollToVisible" }
        if !acts.isEmpty { line += " actions=\(acts.joined(separator: ","))" }
        txt += line + "\n"
    }
    let data = try! JSONSerialization.data(withJSONObject: ["pid": pid, "name": name, "nodeCount": nodes.count, "nodes": json],
                                           options: [.prettyPrinted, .sortedKeys])
    try! data.write(to: outdir.appendingPathComponent("\(name).json"))
    try! txt.write(to: outdir.appendingPathComponent("\(name).txt"), atomically: true, encoding: .utf8)
    log("dump \(name): \(nodes.count) nodes -> \(name).txt")
}

func findFirst(_ want: String, needAction: String? = nil, needSettable: String? = nil) -> AXUIElement? {
    for (el, _) in walk(appEl) {
        let labels = label(el) + (needAction != nil ? [str(attr(el, kAXValueAttribute as String))].compactMap { $0 } : [])
        guard labels.contains(want) else { continue }
        if let a = needAction, !actionNames(el).contains(a) { continue }
        if let s = needSettable, !settable(el, s) { continue }
        return el
    }
    return nil
}

// MARK: observer

let notifications = [
    kAXValueChangedNotification, kAXFocusedUIElementChangedNotification, kAXLayoutChangedNotification,
    kAXAnnouncementRequestedNotification, kAXUIElementDestroyedNotification, kAXCreatedNotification,
    kAXTitleChangedNotification, kAXSelectedTextChangedNotification, kAXSelectedChildrenChangedNotification,
    kAXRowCountChangedNotification, kAXWindowCreatedNotification, kAXFocusedWindowChangedNotification,
    kAXMainWindowChangedNotification, kAXElementBusyChangedNotification, kAXResizedNotification,
    kAXMovedNotification, "AXLiveRegionChanged", "AXLiveRegionCreated", "AXLayoutComplete",
    "AXLoadComplete", "AXInvalidStatusChanged", "AXExpandedChanged", "AXMenuItemSelected",
].map { $0 as String }

var observer: AXObserver?
var notifCount = 0

let callback: AXObserverCallbackWithInfo = { _, element, name, info, _ in
    notifCount += 1
    var extra = ""
    if let info = info as? [String: Any], !info.isEmpty {
        extra = " info=" + info.map { "\($0.key)=\(String(describing: $0.value).prefix(120))" }.joined(separator: ";")
    }
    log("NOTIFY \(name as String) from \(short(element))\(extra)")
}

func startObserver(windowsToo: Bool = true, appToo: Bool = true) {
    var obs: AXObserver?
    let err = AXObserverCreateWithInfoCallback(pid, callback, &obs)
    guard err == .success, let o = obs else { log("observer create failed: \(err.rawValue)"); return }
    observer = o
    var ok: [String] = []
    var bad: [String] = []
    for n in notifications where appToo {
        let e = AXObserverAddNotification(o, appEl, n as CFString, nil)
        if e == .success || e == .notificationAlreadyRegistered { ok.append(n) } else { bad.append("\(n)(\(e.rawValue))") }
    }
    // Also register on each window, since some notifications are only routed per element.
    for w in children(appEl) where windowsToo && str(attr(w, kAXRoleAttribute as String)) == "AXWindow" {
        for n in notifications { _ = AXObserverAddNotification(o, w, n as CFString, nil) }
    }
    CFRunLoopAddSource(CFRunLoopGetCurrent(), AXObserverGetRunLoopSource(o), .defaultMode)
    log("observer registered (app=\(appToo) windows=\(windowsToo)): \(ok.count) app notifications ok; failed: \(bad.joined(separator: ","))")
}

func pump(_ ms: Int) {
    let end = Date().addingTimeInterval(Double(ms) / 1000)
    while Date() < end {
        CFRunLoopRunInMode(.defaultMode, 0.05, false)
    }
}

// MARK: run steps

var logName = "run"
for step in steps {
    let parts = step.split(separator: ":", maxSplits: 1).map(String.init)
    let cmd = parts[0]
    let arg = parts.count > 1 ? parts[1] : ""
    switch cmd {
    case "observe":
        startObserver()
    case "observe-app-only":
        startObserver(windowsToo: false)
    case "observe-window-only":
        startObserver(appToo: false)
    case "dump":
        if logName == "run" { logName = arg }
        dump(arg)
    case "press":
        if let el = findFirst(arg, needAction: kAXPressAction as String) {
            let e = AXUIElementPerformAction(el, kAXPressAction as CFString)
            log("press \"\(arg)\" on \(short(el)) -> \(e == .success ? "success" : "error \(e.rawValue)")")
        } else {
            log("press \"\(arg)\": NO element with that label offers AXPress")
        }
    case "set":
        let kv = arg.split(separator: "=", maxSplits: 1).map(String.init)
        let key = kv[0]
        let val = kv.count > 1 ? kv[1] : ""
        if let el = findFirst(key) {
            let can = settable(el, kAXValueAttribute as String)
            let e = AXUIElementSetAttributeValue(el, kAXValueAttribute as CFString, val as CFString)
            let after = str(attr(el, kAXValueAttribute as String)) ?? "nil"
            log("set \"\(key)\" on \(short(el)) settable=\(can) -> \(e == .success ? "success" : "error \(e.rawValue)"); value now \"\(after)\"")
        } else {
            log("set \"\(key)\": NO element with that label")
        }
    case "focus":
        if let el = findFirst(arg) {
            let e = AXUIElementSetAttributeValue(el, kAXFocusedAttribute as CFString, kCFBooleanTrue)
            log("focus \"\(arg)\" on \(short(el)) -> \(e == .success ? "success" : "error \(e.rawValue)")")
        } else {
            log("focus \"\(arg)\": NO element with that label")
        }
    case "find":
        var hits = 0
        for (el, p) in walk(appEl) {
            let all = label(el) + [str(attr(el, kAXValueAttribute as String))].compactMap { $0 }
            if all.contains(where: { $0.contains(arg) }) {
                hits += 1
                log("find \"\(arg)\": hit at \(p): \(short(el))")
            }
        }
        if hits == 0 { log("find \"\(arg)\": no element contains it") }
    case "front", "hide":
        // kAXFrontmostAttribute / kAXHiddenAttribute on the target's own
        // application element. Hiding it hands activation back to whatever was
        // in front before, without addressing any other process.
        let a = cmd == "front" ? kAXFrontmostAttribute : kAXHiddenAttribute
        let e = AXUIElementSetAttributeValue(appEl, a as CFString, kCFBooleanTrue)
        log("\(cmd) -> \(e == .success ? "success" : "error \(e.rawValue)")")
    case "unhide":
        let e = AXUIElementSetAttributeValue(appEl, kAXHiddenAttribute as CFString, kCFBooleanFalse)
        log("unhide -> \(e == .success ? "success" : "error \(e.rawValue)")")
    case "wait":
        pump(Int(arg) ?? 500)
    case "mark":
        log("---- \(arg)")
    default:
        log("unknown step \(step)")
    }
}
pump(300)
log("notifications received: \(notifCount)")
try? (logLines.joined(separator: "\n") + "\n").write(to: outdir.appendingPathComponent("\(logName).events.log"), atomically: true, encoding: .utf8)
