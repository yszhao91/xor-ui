//! 终端设备查询只回送协议事实；不实现 OSC52 剪贴板和窗口修改请求。
#[derive(Default)]
pub(super) struct TerminalResponses {
    pub(super) bytes: Vec<u8>,
}
impl vt100::Callbacks for TerminalResponses {
    fn unhandled_csi(
        &mut self,
        screen: &mut vt100::Screen,
        i1: Option<u8>,
        _i2: Option<u8>,
        params: &[&[u16]],
        command: char,
    ) {
        if self.bytes.len() > 4096 {
            return;
        }
        match (
            command,
            params.first().and_then(|value| value.first()).copied(),
        ) {
            ('n', Some(6)) => {
                let (row, col) = screen.cursor_position();
                self.bytes.extend_from_slice(
                    format!(
                        "\x1b[{}{};{}R",
                        if i1 == Some(b'?') { "?" } else { "" },
                        row + 1,
                        col + 1
                    )
                    .as_bytes(),
                );
            }
            ('n', Some(5)) => self.bytes.extend_from_slice(b"\x1b[0n"),
            ('c', _) if i1.is_none() => self.bytes.extend_from_slice(b"\x1b[?1;2c"),
            _ => {}
        }
    }
}
