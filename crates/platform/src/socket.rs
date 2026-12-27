//! A WebSocket to a program on this computer, such as a music player that tells what it plays.
//! Plain `ws://127.0.0.1:port/` only: nothing here leaves the computer.
use std::ffi::c_void;
use std::sync::{Arc, Mutex};
use windows::core::*;
use windows::Win32::Foundation::E_FAIL;
use windows::Win32::Networking::WinHttp::*;

struct Handle(*mut c_void);
impl Handle {
    fn new(p: *mut c_void) -> Result<Handle> {
        if p.is_null() {
            Err(Error::from_thread())
        } else {
            Ok(Handle(p))
        }
    }
}
impl Drop for Handle {
    fn drop(&mut self) {
        unsafe {
            let _ = WinHttpCloseHandle(self.0);
        }
    }
}

/// One connection. Another thread can end it with [`Stopper::stop`] while this one waits for a message.
pub struct Socket {
    // Fields drop in order: the socket before the connection before the session.
    ws: Handle,
    _connection: Handle,
    _session: Handle,
    live: Arc<Mutex<bool>>,
}
// SAFETY: WinHTTP handles may be used from any thread; `live` keeps `stop` from touching a closed one.
unsafe impl Send for Socket {}

/// Ends a [`Socket`] from another thread.
#[derive(Clone)]
pub struct Stopper {
    ws: usize,
    live: Arc<Mutex<bool>>,
}
impl Stopper {
    pub fn stop(&self) {
        let live = self.live.lock().unwrap();
        if *live {
            // A close frame: the waiting receive comes back with it, and the socket is closed by its owner.
            unsafe { WinHttpWebSocketShutdown(self.ws as *const c_void, WINHTTP_WEB_SOCKET_SUCCESS_CLOSE_STATUS.0 as u16, None, 0) };
        }
    }
}

fn fail(code: u32) -> Error {
    if code == 0 {
        Error::from(E_FAIL)
    } else {
        Error::from(HRESULT::from_win32(code))
    }
}

impl Socket {
    pub fn open(port: u16) -> Result<Socket> {
        unsafe {
            let agent = HSTRING::from(concat!("BarOK/", env!("CARGO_PKG_VERSION")));
            let session = Handle::new(WinHttpOpen(&agent, WINHTTP_ACCESS_TYPE_NO_PROXY, None, None, 0))?;
            // Resolve, connect, send; receiving waits as long as it must.
            WinHttpSetTimeouts(session.0, 2000, 2000, 2000, 0)?;
            let connection = Handle::new(WinHttpConnect(session.0, w!("127.0.0.1"), port, 0))?;
            let request = Handle::new(WinHttpOpenRequest(connection.0, w!("GET"), w!("/"), None, None, std::ptr::null(), WINHTTP_OPEN_REQUEST_FLAGS(0)))?;
            WinHttpSetOption(Some(request.0 as *const c_void), WINHTTP_OPTION_UPGRADE_TO_WEB_SOCKET, None)?;
            WinHttpSendRequest(request.0, None, None, 0, 0, 0)?;
            WinHttpReceiveResponse(request.0, std::ptr::null_mut())?;
            let (mut code, mut n) = (0u32, 4u32);
            WinHttpQueryHeaders(request.0, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, None, Some(&mut code as *mut _ as _), &mut n, std::ptr::null_mut())?;
            if code != 101 {
                return Err(Error::new(E_FAIL, format!("HTTP {code}")));
            }
            let ws = Handle::new(WinHttpWebSocketCompleteUpgrade(request.0, None))?;
            drop(request);
            Ok(Socket { ws, _connection: connection, _session: session, live: Arc::new(Mutex::new(true)) })
        }
    }

    pub fn stopper(&self) -> Stopper {
        Stopper { ws: self.ws.0 as usize, live: self.live.clone() }
    }

    /// The next text message; `None` once the other side, or a [`Stopper`], has closed it.
    pub fn receive(&self) -> Result<Option<String>> {
        let mut message = vec![];
        let mut buffer = vec![0u8; 16384];
        loop {
            let (mut read, mut kind) = (0u32, WINHTTP_WEB_SOCKET_BUFFER_TYPE(0));
            let code = unsafe { WinHttpWebSocketReceive(self.ws.0, buffer.as_mut_ptr() as _, buffer.len() as u32, &mut read, &mut kind) };
            if code != 0 {
                return Err(fail(code));
            }
            message.extend_from_slice(&buffer[..read as usize]);
            if message.len() > 4 << 20 {
                return Err(Error::new(E_FAIL, "message too long"));
            }
            match kind {
                WINHTTP_WEB_SOCKET_CLOSE_BUFFER_TYPE => return Ok(None),
                WINHTTP_WEB_SOCKET_UTF8_MESSAGE_BUFFER_TYPE => return Ok(Some(String::from_utf8_lossy(&message).into_owned())),
                WINHTTP_WEB_SOCKET_UTF8_FRAGMENT_BUFFER_TYPE | WINHTTP_WEB_SOCKET_BINARY_FRAGMENT_BUFFER_TYPE => {}
                // Not text: start over with the next message.
                _ => message.clear(),
            }
        }
    }

    pub fn send(&self, text: &str) -> Result<()> {
        match unsafe { WinHttpWebSocketSend(self.ws.0, WINHTTP_WEB_SOCKET_UTF8_MESSAGE_BUFFER_TYPE, Some(text.as_bytes())) } {
            0 => Ok(()),
            code => Err(fail(code)),
        }
    }
}

impl Drop for Socket {
    fn drop(&mut self) {
        let mut live = self.live.lock().unwrap();
        if *live {
            unsafe { WinHttpWebSocketClose(self.ws.0, WINHTTP_WEB_SOCKET_SUCCESS_CLOSE_STATUS.0 as u16, None, 0) };
        }
        *live = false;
        // The handles close as the fields drop, after this.
    }
}
