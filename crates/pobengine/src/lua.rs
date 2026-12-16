//! Gọi LuaJIT (lua51.dll đi kèm Path of Building) qua C API tối thiểu.
//! Chỉ dùng trong tiến trình con (worker), không bao giờ trong tiến trình chính của app.

use crate::EngineError;
use std::ffi::{c_char, c_int, c_void, CStr};
use std::path::Path;

type State = *mut c_void;
const LUA_GLOBALSINDEX: c_int = -10002;

struct Api {
    newstate: unsafe extern "C" fn() -> State,
    openlibs: unsafe extern "C" fn(State),
    loadbuffer: unsafe extern "C" fn(State, *const c_char, usize, *const c_char) -> c_int,
    pcall: unsafe extern "C" fn(State, c_int, c_int, c_int) -> c_int,
    getfield: unsafe extern "C" fn(State, c_int, *const c_char),
    pushlstring: unsafe extern "C" fn(State, *const c_char, usize),
    tolstring: unsafe extern "C" fn(State, c_int, *mut usize) -> *const c_char,
    settop: unsafe extern "C" fn(State, c_int),
    close: unsafe extern "C" fn(State),
}

pub struct Lua {
    api: Api,
    state: State,
    // Giữ thư viện sống lâu hơn các con trỏ hàm.
    _lib: libloading::Library,
}

fn load_library(path: &Path) -> Result<libloading::Library, EngineError> {
    #[cfg(windows)]
    {
        // Tìm DLL phụ thuộc (vcruntime140.dll…) trong cùng thư mục với lua51.dll.
        const LOAD_WITH_ALTERED_SEARCH_PATH: u32 = 0x8;
        // SAFETY: nạp DLL của PoB đã kiểm SHA-1 khi tải về; hàm khởi tạo của nó không có điều kiện đặc biệt.
        unsafe {
            libloading::os::windows::Library::load_with_flags(path, LOAD_WITH_ALTERED_SEARCH_PATH)
                .map(Into::into)
                .map_err(|e| EngineError::Lua(format!("không nạp được {}: {e}", path.display())))
        }
    }
    #[cfg(not(windows))]
    {
        // SAFETY: như trên; trên Linux chỉ dùng cho test với libluajit.so.
        // RTLD_GLOBAL để module C (lua-utf8.so) thấy được các hàm lua_*.
        use libloading::os::unix::{Library, RTLD_GLOBAL, RTLD_NOW};
        unsafe {
            Library::open(Some(path), RTLD_NOW | RTLD_GLOBAL)
                .map(Into::into)
                .map_err(|e| EngineError::Lua(format!("không nạp được {}: {e}", path.display())))
        }
    }
}

macro_rules! sym {
    ($lib:expr, $name:literal) => {
        // SAFETY: chữ ký khớp C API của Lua 5.1 / LuaJIT.
        *unsafe { $lib.get($name) }.map_err(|e| {
            EngineError::Lua(format!("thiếu hàm {}: {e}", String::from_utf8_lossy($name)))
        })?
    };
}

impl Lua {
    pub fn open(lib_path: &Path) -> Result<Lua, EngineError> {
        let lib = load_library(lib_path)?;
        let api = Api {
            newstate: sym!(lib, b"luaL_newstate\0"),
            openlibs: sym!(lib, b"luaL_openlibs\0"),
            loadbuffer: sym!(lib, b"luaL_loadbuffer\0"),
            pcall: sym!(lib, b"lua_pcall\0"),
            getfield: sym!(lib, b"lua_getfield\0"),
            pushlstring: sym!(lib, b"lua_pushlstring\0"),
            tolstring: sym!(lib, b"lua_tolstring\0"),
            settop: sym!(lib, b"lua_settop\0"),
            close: sym!(lib, b"lua_close\0"),
        };
        // SAFETY: các hàm vừa nạp từ thư viện Lua hợp lệ.
        let state = unsafe { (api.newstate)() };
        if state.is_null() {
            return Err(EngineError::Lua("luaL_newstate thất bại".into()));
        }
        unsafe { (api.openlibs)(state) };
        Ok(Lua {
            api,
            state,
            _lib: lib,
        })
    }

    /// Lấy chuỗi ở đỉnh stack rồi xoá stack.
    fn take_string(&self) -> String {
        let mut len = 0usize;
        // SAFETY: state hợp lệ; tolstring trả về con trỏ sống tới khi giá trị bị pop.
        let s = unsafe {
            let p = (self.api.tolstring)(self.state, -1, &mut len);
            if p.is_null() {
                String::new()
            } else {
                String::from_utf8_lossy(std::slice::from_raw_parts(p as *const u8, len))
                    .into_owned()
            }
        };
        unsafe { (self.api.settop)(self.state, 0) };
        s
    }

    /// Chạy một đoạn mã Lua.
    pub fn exec(&self, code: &str, name: &CStr) -> Result<(), EngineError> {
        // SAFETY: buffer và tên hợp lệ trong suốt lời gọi.
        let rc = unsafe {
            (self.api.loadbuffer)(
                self.state,
                code.as_ptr() as *const c_char,
                code.len(),
                name.as_ptr(),
            )
        };
        if rc != 0 {
            return Err(EngineError::Lua(self.take_string()));
        }
        let rc = unsafe { (self.api.pcall)(self.state, 0, 0, 0) };
        if rc != 0 {
            return Err(EngineError::Lua(self.take_string()));
        }
        Ok(())
    }

    /// Gọi hàm toàn cục `name(arg)` trả về một chuỗi.
    pub fn call(&self, name: &CStr, arg: &str) -> Result<String, EngineError> {
        // SAFETY: state hợp lệ, chuỗi được Lua sao chép.
        unsafe {
            (self.api.settop)(self.state, 0);
            (self.api.getfield)(self.state, LUA_GLOBALSINDEX, name.as_ptr());
            (self.api.pushlstring)(self.state, arg.as_ptr() as *const c_char, arg.len());
            let rc = (self.api.pcall)(self.state, 1, 1, 0);
            let out = self.take_string();
            if rc != 0 {
                return Err(EngineError::Lua(out));
            }
            Ok(out)
        }
    }
}

impl Drop for Lua {
    fn drop(&mut self) {
        // SAFETY: state do chính struct này tạo và chưa đóng.
        unsafe { (self.api.close)(self.state) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Chạy khi có biến môi trường RUNEGLASS_TEST_LUAJIT trỏ tới libluajit.so / lua51.dll.
    #[test]
    fn call_roundtrip() {
        let Ok(lib) = std::env::var("RUNEGLASS_TEST_LUAJIT") else {
            eprintln!("bỏ qua: chưa đặt RUNEGLASS_TEST_LUAJIT");
            return;
        };
        let lua = Lua::open(Path::new(&lib)).unwrap();
        lua.exec("function twice(s) return s .. s end", c"t")
            .unwrap();
        assert_eq!(lua.call(c"twice", "ab").unwrap(), "abab");
        assert!(lua
            .exec("error('boom')", c"t")
            .unwrap_err()
            .to_string()
            .contains("boom"));
        assert!(lua.call(c"nope", "x").is_err());
    }
}
