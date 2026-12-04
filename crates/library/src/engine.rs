//! Worker-thread binding to the Relate v2 ABI. Every raw handle is created,
//! used and released on this thread. Result strings are copied before release.
use anyhow::{Context, Result, bail, ensure};
use libloading::Library;
use serde_json::Value;
use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::path::{Path, PathBuf};
use std::{env, ptr, slice, str};

type Handle = *mut c_void;
type Out = *mut Handle;
type Text = *const c_char;
type ErrorOut = *mut *mut c_char;
type Status = c_int;

macro_rules! bindings {
    ($($name:ident($($arg:ty),*) -> $ret:ty;)+) => {
        struct Api {
            $($name: unsafe extern "C" fn($($arg),*) -> $ret,)+
            _library: Library,
        }
        impl Api {
            fn load(file: &Path) -> Result<Self> {
                // Only the packaged engine or an explicit absolute override may be loaded.
                let library = unsafe { Library::new(file) }.with_context(|| {
                    format!("Open embedded Relate engine at {}. Install librelate_ffi or set RELATE_LIB to its absolute path", file.display())
                })?;
                // Check the ABI before resolving or invoking its version-specific functions.
                unsafe {
                    let version = library.get::<unsafe extern "C" fn() -> c_int>(b"relate_abi_version\0")?;
                    ensure!(version() == 2, "Embedded Relate requires ABI version 2");
                    Ok(Self {
                        $($name: *library.get(concat!(stringify!($name), "\0").as_bytes())?,)+
                        _library: library,
                    })
                }
            }
        }
    }
}

bindings! {
    relate_database_open(Text, Out, ErrorOut) -> Status;
    relate_database_open_read_only(Text, Out, ErrorOut) -> Status;
    relate_database_close(Handle) -> Status;
    relate_connect_namespace(Handle, Text, Out, ErrorOut) -> Status;
    relate_disconnect(Handle) -> Status;
    relate_conn_begin(Handle, ErrorOut) -> Status;
    relate_conn_rollback(Handle, ErrorOut) -> Status;
    relate_conn_commit(Handle, ErrorOut, ErrorOut) -> Status;
    relate_params_new() -> Handle;
    relate_params_free(Handle) -> ();
    relate_params_put_null(Handle, Text, ErrorOut) -> Status;
    relate_params_put_bool(Handle, Text, u8, ErrorOut) -> Status;
    relate_params_put_int(Handle, Text, i64, ErrorOut) -> Status;
    relate_params_put_string(Handle, Text, Text, usize, ErrorOut) -> Status;
    relate_query_params(Handle, Text, Handle, Out, ErrorOut) -> Status;
    relate_destroy_result(Handle) -> ();
    relate_row_count(Handle) -> i64;
    relate_result_is_error(Handle) -> u8;
    relate_result_error_json(Handle) -> Text;
    relate_value_at(Handle, i64, i64) -> Handle;
    relate_value_string(Handle, *mut usize) -> Text;
    relate_free_string(*mut c_char) -> ();
}

fn library_path() -> Result<PathBuf> {
    if let Some(path) = env::var_os("RELATE_LIB") {
        let path = PathBuf::from(path);
        ensure!(path.is_absolute(), "RELATE_LIB must be absolute");
        return Ok(path);
    }
    let exe = env::current_exe()?;
    let dir = exe.parent().context("Executable directory unavailable")?;
    #[cfg(target_os = "macos")]
    let path = dir.join("../Frameworks/librelate_ffi.dylib");
    #[cfg(not(target_os = "macos"))]
    let path = dir.join("librelate_ffi.so");
    Ok(path)
}

impl Api {
    fn call(&self, perform: impl FnOnce(ErrorOut) -> Status) -> Result<()> {
        let mut err = ptr::null_mut();
        if perform(&mut err) != 0 {
            // Fallible calls return caller-owned, NUL-terminated JSON, or null.
            let message = if err.is_null() {
                "Unknown Relate engine error".to_owned()
            } else {
                unsafe {
                    let message = CStr::from_ptr(err).to_string_lossy().into_owned();
                    (self.relate_free_string)(err);
                    message
                }
            };
            bail!("{message}");
        }
        Ok(())
    }
}

struct OwnedHandle {
    pointer: Handle,
    free: unsafe extern "C" fn(Handle),
}

impl Drop for OwnedHandle {
    fn drop(&mut self) {
        // The handle and its destructor originate from the same loaded engine.
        unsafe { (self.free)(self.pointer) };
    }
}

pub(crate) struct Engine {
    api: Api,
    db: Handle,
    connection: Handle,
}

impl Engine {
    pub fn open(path: &Path) -> Result<Self> {
        Self::open_mode(path, false)
    }

    pub fn open_read_only(path: &Path) -> Result<Self> {
        Self::open_mode(path, true)
    }

    fn open_mode(path: &Path, read_only: bool) -> Result<Self> {
        let api = Api::load(&library_path()?)?;
        let path = CString::new(
            path.to_str()
                .context("Relate requires a UTF-8 library path")?,
        )?;
        let mut db = ptr::null_mut();
        let mut connection = ptr::null_mut();
        // Open and connect initialize out-handles only on success.
        unsafe {
            let open = if read_only {
                api.relate_database_open_read_only
            } else {
                api.relate_database_open
            };
            api.call(|err| open(path.as_ptr(), &mut db, err))?;
            if let Err(err) = api
                .call(|err| (api.relate_connect_namespace)(db, ptr::null(), &mut connection, err))
            {
                (api.relate_database_close)(db);
                return Err(err);
            }
        }
        Ok(Self {
            api,
            db,
            connection,
        })
    }

    /// All studio queries either return no data or put an owned UTF-8 field first.
    pub fn query(&mut self, sql: &str, values: &[(&str, Value)]) -> Result<Vec<String>> {
        let api = &self.api;
        let query = CString::new(sql)?;
        // The builder copies the parameter name and the given bytes on each call.
        let params = OwnedHandle {
            pointer: unsafe { (api.relate_params_new)() },
            free: api.relate_params_free,
        };
        for (name, value) in values {
            let name = CString::new(*name)?;
            let p = params.pointer;
            let n = name.as_ptr();
            unsafe {
                match value {
                    Value::Null => api.call(|e| (api.relate_params_put_null)(p, n, e))?,
                    Value::Bool(b) => {
                        api.call(|e| (api.relate_params_put_bool)(p, n, u8::from(*b), e))?
                    }
                    Value::String(s) => api.call(|e| {
                        (api.relate_params_put_string)(p, n, s.as_ptr().cast(), s.len(), e)
                    })?,
                    Value::Number(num) => {
                        let i = num
                            .as_i64()
                            .context("Expected a signed integer parameter")?;
                        api.call(|e| (api.relate_params_put_int)(p, n, i, e))?;
                    }
                    _ => bail!("Unsupported query parameter {name:?}"),
                }
            }
        }
        let mut result = ptr::null_mut();
        // A successful outer call owns a result, including when the statement itself failed.
        unsafe {
            api.call(|e| {
                (api.relate_query_params)(
                    self.connection,
                    query.as_ptr(),
                    params.pointer,
                    &mut result,
                    e,
                )
            })?;
        }
        let result = OwnedHandle {
            pointer: result,
            free: api.relate_destroy_result,
        };
        let r = result.pointer;
        unsafe {
            if (api.relate_result_is_error)(r) != 0 {
                let error = (api.relate_result_error_json)(r);
                ensure!(!error.is_null(), "Relate statement failed without details");
                bail!("{}", CStr::from_ptr(error).to_string_lossy());
            }
            let mut rows = Vec::new();
            for row in 0..(api.relate_row_count)(r) {
                let value = (api.relate_value_at)(r, row, 0);
                let mut len = 0;
                let string = (api.relate_value_string)(value, &mut len);
                ensure!(
                    !string.is_null(),
                    "Expected a string in the first query column"
                );
                let bytes = slice::from_raw_parts(string.cast::<u8>(), len);
                rows.push(str::from_utf8(bytes)?.to_string());
            }
            Ok(rows)
        }
    }

    pub fn transaction<T>(&mut self, write: impl FnOnce(&mut Self) -> Result<T>) -> Result<T> {
        unsafe {
            self.api
                .call(|e| (self.api.relate_conn_begin)(self.connection, e))?
        };
        let result = write(self).and_then(|value| {
            let mut bookmark = ptr::null_mut();
            unsafe {
                self.api
                    .call(|e| (self.api.relate_conn_commit)(self.connection, &mut bookmark, e))?;
                (self.api.relate_free_string)(bookmark);
            }
            Ok(value)
        });
        if result.is_err() {
            // A failed commit may already have aborted. Preserve the original error.
            let _ = unsafe {
                self.api
                    .call(|e| (self.api.relate_conn_rollback)(self.connection, e))
            };
        }
        result
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        // Drop the connection before the database, then Api releases the library.
        unsafe {
            (self.api.relate_disconnect)(self.connection);
            (self.api.relate_database_close)(self.db);
        }
    }
}
