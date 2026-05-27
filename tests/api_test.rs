use ib_input_simulator::*;

#[test]
fn test_sendtype_any_driver_fallback_order() {
    let order = SendType::any_driver_fallback();
    assert_eq!(order.len(), 5);
    assert_eq!(order[0], SendType::Logitech);
    assert_eq!(order[1], SendType::LogitechGHubNew);
    assert_eq!(order[2], SendType::Razer);
    assert_eq!(order[3], SendType::DD);
    assert_eq!(order[4], SendType::MouClassInputInjection);
}

#[test]
fn test_keyboard_modifiers_to_vk() {
    assert_eq!(KeyboardModifiers::LCTRL.to_vk(), Some(0xA2));
    assert_eq!(KeyboardModifiers::LSHIFT.to_vk(), Some(0xA0));
    assert_eq!(KeyboardModifiers::LALT.to_vk(), Some(0xA4));
    assert_eq!(KeyboardModifiers::LWIN.to_vk(), Some(0x5B));
    assert_eq!(KeyboardModifiers::RCTRL.to_vk(), Some(0xA3));
    assert_eq!(KeyboardModifiers::RSHIFT.to_vk(), Some(0xA1));
    assert_eq!(KeyboardModifiers::RALT.to_vk(), Some(0xA5));
    assert_eq!(KeyboardModifiers::RWIN.to_vk(), Some(0x5C));
}

#[test]
fn test_modifiers_arrays_are_complements() {
    let forward: Vec<_> = KeyboardModifiers::ALL.iter().collect();
    let reverse: Vec<_> = KeyboardModifiers::REVERSE.iter().collect();
    assert_eq!(forward.len(), 8);
    assert_eq!(reverse.len(), 8);
    for i in 0..8 {
        assert_eq!(forward[i], reverse[7 - i]);
    }
}

#[test]
fn test_mouse_button_conversion() {
    let btn = MouseButton::LEFT;
    assert_eq!(btn.down_flag(), MouseButton::LEFT_DOWN);
    assert_eq!(btn.up_flag(), MouseButton::LEFT_UP);
    
    let btn = MouseButton::RIGHT;
    assert_eq!(btn.down_flag(), MouseButton::RIGHT_DOWN);
    assert_eq!(btn.up_flag(), MouseButton::RIGHT_UP);
}

#[test]
fn test_usb_vk_to_usage() {
    assert_eq!(keyboard_vk_to_usage(0x41), 0x04); // A
    assert_eq!(keyboard_vk_to_usage(0x0D), 0x28); // ENTER
    assert_eq!(keyboard_vk_to_usage(0x70), 0x3A); // F1
    assert_eq!(keyboard_vk_to_usage(0xFF), 0x00); // Unmapped
}