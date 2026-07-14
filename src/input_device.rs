use std::fmt::Display;

use evdev::{Device, KeyCode, RelativeAxisCode};

pub struct InputDevice {
    pub name: String,
    pub device: Device,
    pub device_type: DeviceType,
}

impl Display for InputDevice {
    fn fmt(&self, fmt: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(fmt, "name: {}, type: {}", self.name, self.device_type)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DeviceType {
    Mouse,
    Keyboard,
    Other,
}

impl From<&Device> for DeviceType {
    fn from(device: &Device) -> Self {
        let has_relative = device
            .supported_relative_axes()
            .map(|axes| {
                axes.contains(RelativeAxisCode::REL_X) && axes.contains(RelativeAxisCode::REL_Y)
            })
            .unwrap_or(false);

        let has_keyboard_keys = device.supported_keys().is_some_and(|keys| {
            keys.contains(KeyCode::KEY_A)
                || keys.contains(KeyCode::KEY_ENTER)
                || keys.contains(KeyCode::KEY_SPACE)
        });

        if has_relative {
            DeviceType::Mouse
        } else if has_keyboard_keys {
            DeviceType::Keyboard
        } else {
            DeviceType::Other
        }
    }
}

impl Display for DeviceType {
    fn fmt(&self, fmt: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = match self {
            DeviceType::Mouse => "Mouse",
            DeviceType::Keyboard => "Keyboard",
            DeviceType::Other => "Other",
        };

        fmt.write_str(name)
    }
}

pub fn discover_devices() -> Vec<InputDevice> {
    let mut devices = Vec::new();

    for (_, device) in evdev::enumerate() {
        let Some(name) = device.name() else {
            continue;
        };

        let device_type = DeviceType::from(&device);

        match device_type {
            DeviceType::Mouse | DeviceType::Keyboard => {
                devices.push(InputDevice {
                    name: name.to_owned(),
                    device_type,
                    device,
                });
            }
            DeviceType::Other => (),
        }
    }

    devices
}
