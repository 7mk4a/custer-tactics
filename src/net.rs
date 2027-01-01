//! Talks to the community server you choose, fetches map images, and looks for a new version on GitHub. Nothing else goes online.
use std::ptr::{null, null_mut};
use windows_sys::Win32::Networking::WinHttp::*;
use crate::gfx::wide;

pub fn ok_address(u: &str) -> bool { (u.starts_with("https://") && u.len() > 11) || u.starts_with("http://127.0.0.1:") }
/// Returns the status (0 = couldn't connect) and the answer.
pub fn ask(method: &str, url: &str, key: &str, body: &str, max: usize) -> (u32, Vec<u8>) { go(method, url, key, body, max, false) }
/// A public file. Unlike the rest it may be sent on to another https address, as GitHub does.
pub fn get(url: &str, max: usize) -> (u32, Vec<u8>) { go("GET", url, "", "", max, true) }
fn go(method: &str, url: &str, key: &str, body: &str, max: usize, follow: bool) -> (u32, Vec<u8>) { unsafe {
    let fail = (0, vec![]); let Some((scheme, rest)) = url.split_once("://") else { return fail }; let (host, path) = rest.split_once('/').map_or((rest, String::new()), |(h, p)| (h, p.to_string()));
    let secure = scheme == "https"; let (name, port) = match host.split_once(':') { Some((h, p)) => (h, p.parse().unwrap_or(443u16)), None => (host, if secure { 443 } else { 80 }) };
    let s = WinHttpOpen(wide("CusterTactics/2.0").as_ptr(), WINHTTP_ACCESS_TYPE_DEFAULT_PROXY, null(), null(), 0); if s.is_null() { return fail; }
    WinHttpSetTimeouts(s, 5000, 5000, 10000, 15000); let (mut out, mut st) = (vec![], 0u32);
    let c = WinHttpConnect(s, wide(name).as_ptr(), port, 0); let r = if c.is_null() { null_mut() } else { WinHttpOpenRequest(c, wide(method).as_ptr(), wide(&format!("/{path}")).as_ptr(), null(), null(), null(), if secure { WINHTTP_FLAG_SECURE } else { 0 }) };
    if !r.is_null() {
        if !follow { let no = WINHTTP_DISABLE_REDIRECTS; WinHttpSetOption(r, WINHTTP_OPTION_DISABLE_FEATURE, &no as *const _ as _, 4); } let h = if key.is_empty() { vec![0u16] } else { wide(&format!("X-Custer-Key: {key}")) };
        if WinHttpSendRequest(r, if key.is_empty() { null() } else { h.as_ptr() }, if key.is_empty() { 0 } else { u32::MAX }, body.as_ptr() as _, body.len() as u32, body.len() as u32, 0) != 0 && WinHttpReceiveResponse(r, null_mut()) != 0 {
            let mut n = 4u32; WinHttpQueryHeaders(r, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, null(), &mut st as *mut _ as _, &mut n, null_mut());
            let mut b = vec![0u8; 32768]; loop { let mut got = 0; if WinHttpReadData(r, b.as_mut_ptr() as _, b.len() as u32, &mut got) == 0 { st = 0; break; } if got == 0 { break; } out.extend_from_slice(&b[..got as usize]); if out.len() > max { st = 0; break; } }
        }
        WinHttpCloseHandle(r);
    }
    if !c.is_null() { WinHttpCloseHandle(c); } WinHttpCloseHandle(s); (st, out)
} }
