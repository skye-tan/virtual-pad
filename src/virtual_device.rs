use evdev::{
    AbsInfo, AbsoluteAxisCode, AttributeSet, InputEvent, KeyCode, UinputAbsSetup,
    uinput::VirtualDevice,
};

use crate::constant::{
    ALPHABET_KEYS, FUNCTION_KEYS, GAMEPAD_BUTTONS, KEYPAD_KEYS, NUMBER_KEYS, SPECIAL_KEYS,
    SYMBOL_KEYS,
};

pub struct VirtualPad {
    virtual_device: VirtualDevice,
}

impl VirtualPad {
    pub fn new(name: &str) -> anyhow::Result<Self> {
        let stick = AbsInfo::new(0, -0x8000, 0x8000, 16, 128, 0);
        let trigger = AbsInfo::new(0, 0, 1023, 0, 0, 0);
        let hat = AbsInfo::new(0, -1, 1, 0, 0, 0);

        let abs_x = UinputAbsSetup::new(AbsoluteAxisCode::ABS_X, stick);
        let abs_y = UinputAbsSetup::new(AbsoluteAxisCode::ABS_Y, stick);
        let abs_z = UinputAbsSetup::new(AbsoluteAxisCode::ABS_Z, trigger);
        let abs_rx = UinputAbsSetup::new(AbsoluteAxisCode::ABS_RX, stick);
        let abs_ry = UinputAbsSetup::new(AbsoluteAxisCode::ABS_RY, stick);
        let abs_rz = UinputAbsSetup::new(AbsoluteAxisCode::ABS_RZ, trigger);
        let abs_hat0x = UinputAbsSetup::new(AbsoluteAxisCode::ABS_HAT0X, hat);
        let abs_hat0y = UinputAbsSetup::new(AbsoluteAxisCode::ABS_HAT0Y, hat);

        let mut keys = AttributeSet::<KeyCode>::new();
        for (_, key_code) in GAMEPAD_BUTTONS {
            keys.insert(*key_code);
        }

        let virtual_device = VirtualDevice::builder()?
            .name(name)
            .with_absolute_axis(&abs_x)?
            .with_absolute_axis(&abs_y)?
            .with_absolute_axis(&abs_z)?
            .with_absolute_axis(&abs_rx)?
            .with_absolute_axis(&abs_ry)?
            .with_absolute_axis(&abs_rz)?
            .with_absolute_axis(&abs_hat0x)?
            .with_absolute_axis(&abs_hat0y)?
            .with_keys(&keys)?
            .build()?;

        Ok(VirtualPad { virtual_device })
    }

    pub fn emit(&mut self, events: &[InputEvent]) -> anyhow::Result<()> {
        self.virtual_device.emit(events)?;
        Ok(())
    }
}

pub struct VirtualKeyboard {
    virtual_device: VirtualDevice,
}

impl VirtualKeyboard {
    pub fn new() -> anyhow::Result<Self> {
        let mut keys = AttributeSet::<KeyCode>::new();

        for (_, key_code) in ALPHABET_KEYS {
            keys.insert(*key_code);
        }

        for (_, key_code) in NUMBER_KEYS {
            keys.insert(*key_code);
        }

        for (_, key_code) in FUNCTION_KEYS {
            keys.insert(*key_code);
        }

        for (_, key_code) in SPECIAL_KEYS {
            keys.insert(*key_code);
        }

        for (_, key_code) in SYMBOL_KEYS {
            keys.insert(*key_code);
        }

        for (_, key_code) in KEYPAD_KEYS {
            keys.insert(*key_code);
        }

        let virtual_device = VirtualDevice::builder()?
            .name("virtual-keyboard")
            .with_keys(&keys)?
            .build()?;

        Ok(VirtualKeyboard { virtual_device })
    }

    pub fn emit(&mut self, events: &[InputEvent]) -> anyhow::Result<()> {
        self.virtual_device.emit(events)?;
        Ok(())
    }
}
