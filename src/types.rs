use bitflags::bitflags;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SendType {
    AnyDriver = 0,
    SendInput = 1,
    Logitech = 2,
    LogitechGHubNew = 6,
    Razer = 3,
    DD = 4,
    MouClassInputInjection = 5,
}

impl SendType {
    pub fn any_driver_fallback() -> &'static [SendType] {
        &[
            SendType::Logitech,
            SendType::LogitechGHubNew,
            SendType::Razer,
            SendType::DD,
            SendType::MouClassInputInjection,
            SendType::SendInput,
        ]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveMode {
    Absolute,
    Relative,
}

bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct MouseButton: u32 {
        const LEFT       = 0x0002;
        const LEFT_DOWN  = 0x0002;
        const LEFT_UP    = 0x0004;
        const RIGHT      = 0x0008;
        const RIGHT_DOWN = 0x0008;
        const RIGHT_UP   = 0x0010;
        const MIDDLE       = 0x0020;
        const MIDDLE_DOWN  = 0x0020;
        const MIDDLE_UP    = 0x0040;
        const XBUTTON1     = 0x0080;
        const XBUTTON1_DOWN = 0x0080;
        const XBUTTON1_UP  = 0x0100;
        const XBUTTON2     = 0x0200;
        const XBUTTON2_DOWN = 0x0200;
        const XBUTTON2_UP  = 0x0400;
    }
}

impl MouseButton {
    pub fn down_flag(self) -> MouseButton {
        match self {
            MouseButton::LEFT | MouseButton::LEFT_DOWN => MouseButton::LEFT_DOWN,
            MouseButton::RIGHT | MouseButton::RIGHT_DOWN => MouseButton::RIGHT_DOWN,
            MouseButton::MIDDLE | MouseButton::MIDDLE_DOWN => MouseButton::MIDDLE_DOWN,
            MouseButton::XBUTTON1 | MouseButton::XBUTTON1_DOWN => MouseButton::XBUTTON1_DOWN,
            MouseButton::XBUTTON2 | MouseButton::XBUTTON2_DOWN => MouseButton::XBUTTON2_DOWN,
            _ => self,
        }
    }
    pub fn up_flag(self) -> MouseButton {
        match self {
            MouseButton::LEFT | MouseButton::LEFT_UP => MouseButton::LEFT_UP,
            MouseButton::RIGHT | MouseButton::RIGHT_UP => MouseButton::RIGHT_UP,
            MouseButton::MIDDLE | MouseButton::MIDDLE_UP => MouseButton::MIDDLE_UP,
            MouseButton::XBUTTON1 | MouseButton::XBUTTON1_UP => MouseButton::XBUTTON1_UP,
            MouseButton::XBUTTON2 | MouseButton::XBUTTON2_UP => MouseButton::XBUTTON2_UP,
            _ => self,
        }
    }
}

bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct KeyboardModifiers: u32 {
        const LCTRL  = 1;
        const LSHIFT = 2;
        const LALT   = 4;
        const LWIN   = 8;
        const RCTRL  = 16;
        const RSHIFT = 32;
        const RALT   = 64;
        const RWIN   = 128;
    }
}

impl KeyboardModifiers {
    pub const ALL: [KeyboardModifiers; 8] = [
        KeyboardModifiers::LCTRL,
        KeyboardModifiers::LSHIFT,
        KeyboardModifiers::LALT,
        KeyboardModifiers::LWIN,
        KeyboardModifiers::RCTRL,
        KeyboardModifiers::RSHIFT,
        KeyboardModifiers::RALT,
        KeyboardModifiers::RWIN,
    ];

    pub const REVERSE: [KeyboardModifiers; 8] = [
        KeyboardModifiers::RWIN,
        KeyboardModifiers::RALT,
        KeyboardModifiers::RSHIFT,
        KeyboardModifiers::RCTRL,
        KeyboardModifiers::LWIN,
        KeyboardModifiers::LALT,
        KeyboardModifiers::LSHIFT,
        KeyboardModifiers::LCTRL,
    ];

    pub fn to_vk(self) -> Option<u16> {
        match self {
            KeyboardModifiers::LCTRL => Some(0xA2),
            KeyboardModifiers::LSHIFT => Some(0xA0),
            KeyboardModifiers::LALT => Some(0xA4),
            KeyboardModifiers::LWIN => Some(0x5B),
            KeyboardModifiers::RCTRL => Some(0xA3),
            KeyboardModifiers::RSHIFT => Some(0xA1),
            KeyboardModifiers::RALT => Some(0xA5),
            KeyboardModifiers::RWIN => Some(0x5C),
            _ => None,
        }
    }
}
