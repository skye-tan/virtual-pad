use std::collections::VecDeque;
use std::{collections::HashMap, sync::LazyLock, time::Instant};

use evdev::{AbsoluteAxisCode, EventType, InputEvent, KeyCode};

use crate::config::{ButtonMapping, Config, MouseMapping, Stick};
use crate::constant::{
    ALPHABET_KEYS, FUNCTION_KEYS, GAMEPAD_BUTTONS, KEYPAD_KEYS, MOUSE_BUTTONS, NUMBER_KEYS,
    SPECIAL_KEYS,
};
use crate::input_device::{DeviceType, InputDevice};
use crate::virtual_device::{VirtualKeyboard, VirtualPad};

static KEY_LOOKUP: LazyLock<HashMap<String, KeyCode>> = LazyLock::new(build_key_lookup);

pub(crate) struct Mapper {
    mouse_grab_hotkey: Option<KeyCode>,
    mouse_grab_hotkey_is_pressed: bool,

    mouse_states: HashMap<String, MouseState>,
    mouse_mappings: Vec<MouseMapping>,
    button_mappings: Vec<ButtonMapping>,
}

impl Mapper {
    pub(crate) fn new(config: &Config) -> Self {
        Mapper {
            mouse_grab_hotkey: config
                .mouse_grab_hotkey
                .as_ref()
                .map(|mouse_grab_hotkey| *KEY_LOOKUP.get(mouse_grab_hotkey).unwrap()),
            mouse_grab_hotkey_is_pressed: false,

            mouse_states: HashMap::new(),
            mouse_mappings: config.mouse.clone(),
            button_mappings: config.button.clone(),
        }
    }

    pub(crate) fn process_event(
        &mut self,
        virtual_pad: &mut VirtualPad,
        virtual_keyboard: Option<&mut VirtualKeyboard>,
        device_name: &str,
        event: &InputEvent,
    ) -> anyhow::Result<()> {
        match event.event_type() {
            EventType::KEY => {
                self.process_key_event(virtual_pad, virtual_keyboard, device_name, event)
            }
            EventType::RELATIVE => self.process_relative_event(virtual_pad, device_name, event),
            _ => Ok(()),
        }
    }

    fn process_key_event(
        &mut self,
        virtual_pad: &mut VirtualPad,
        virtual_keyboard: Option<&mut VirtualKeyboard>,
        device_name: &str,
        event: &InputEvent,
    ) -> anyhow::Result<()> {
        let key_code = event.code();
        let is_pressed = event.value() != 0;
        let key_value = if is_pressed { 1 } else { 0 };
        let mut is_mapped = false;

        if let Some(mouse_grab_hotkey) = self.mouse_grab_hotkey
            && is_pressed
            && mouse_grab_hotkey.0 == key_code
        {
            self.mouse_grab_hotkey_is_pressed = true;
            is_mapped = true;
        }

        for button_mapping in &self.button_mappings {
            if !button_mapping.name.is_match(device_name) {
                continue;
            }

            let input_key = match KEY_LOOKUP.get(&button_mapping.input) {
                Some(key_code) => key_code,
                None => {
                    continue;
                }
            };

            let output_key = match KEY_LOOKUP.get(&button_mapping.output) {
                Some(key_code) => key_code,
                None => {
                    continue;
                }
            };

            if input_key.0 == key_code {
                virtual_pad.emit(&[InputEvent::new(1, output_key.0, key_value)])?;
                is_mapped = true;
            }
        }

        if !is_mapped && let Some(virtual_keyboard) = virtual_keyboard {
            virtual_keyboard.emit(&[InputEvent::new(1, key_code, key_value)])?;
        }

        Ok(())
    }

    fn process_relative_event(
        &mut self,
        virtual_pad: &mut VirtualPad,
        device_name: &str,
        event: &InputEvent,
    ) -> anyhow::Result<()> {
        let axis_code = event.code();
        let mouse_value = event.value();

        let matching_mappings: Vec<&MouseMapping> = self
            .mouse_mappings
            .iter()
            .filter(|mouse_mapping| mouse_mapping.name.is_match(device_name))
            .collect();

        for mouse_mapping in matching_mappings {
            let mouse_state = self.mouse_states.entry(device_name.to_owned()).or_default();

            mouse_state.last_event = Instant::now();

            match axis_code {
                0 => {
                    // REL_X
                    mouse_state.x_axes.insert(mouse_value);
                }
                1 => {
                    // REL_Y
                    mouse_state.y_axes.insert(mouse_value);
                }
                _ => continue,
            }

            let (abs_x, abs_y) = match mouse_mapping.stick {
                Stick::Left => (AbsoluteAxisCode::ABS_X, AbsoluteAxisCode::ABS_Y),
                Stick::Right => (AbsoluteAxisCode::ABS_RX, AbsoluteAxisCode::ABS_RY),
            };

            virtual_pad.emit(&[
                InputEvent::new(
                    3,
                    abs_x.0,
                    mouse_state.x_axes.average(mouse_mapping.sensitivity),
                ),
                InputEvent::new(
                    3,
                    abs_y.0,
                    mouse_state.y_axes.average(mouse_mapping.sensitivity),
                ),
            ])?;
        }

        Ok(())
    }

    pub(crate) fn tick(
        &mut self,
        virtual_pad: &mut VirtualPad,
        input_devices: &mut Vec<InputDevice>,
    ) -> anyhow::Result<()> {
        if self.mouse_grab_hotkey_is_pressed {
            for input_device in input_devices {
                if input_device.device_type != DeviceType::Mouse {
                    continue;
                }

                if input_device.device.is_grabbed() {
                    input_device.device.ungrab()?;
                } else {
                    input_device.device.grab()?;
                }
            }

            self.mouse_grab_hotkey_is_pressed = false;
        }

        for (device_name, state) in &mut self.mouse_states {
            let Some(mouse_mapping) = self
                .mouse_mappings
                .iter()
                .find(|mouse_mapping| mouse_mapping.name.is_match(device_name))
            else {
                continue;
            };

            if Instant::now().duration_since(state.last_event) < mouse_mapping.release_timeout {
                continue;
            }

            state.x_axes.insert(0);
            state.y_axes.insert(0);

            let (abs_x, abs_y) = match mouse_mapping.stick {
                Stick::Left => (AbsoluteAxisCode::ABS_X, AbsoluteAxisCode::ABS_Y),
                Stick::Right => (AbsoluteAxisCode::ABS_RX, AbsoluteAxisCode::ABS_RY),
            };

            virtual_pad.emit(&[
                InputEvent::new(3, abs_x.0, state.x_axes.average(mouse_mapping.sensitivity)),
                InputEvent::new(3, abs_y.0, state.y_axes.average(mouse_mapping.sensitivity)),
            ])?;
        }

        Ok(())
    }
}

struct MouseState {
    x_axes: ShiftQueue,
    y_axes: ShiftQueue,
    last_event: Instant,
}

impl Default for MouseState {
    fn default() -> Self {
        MouseState {
            x_axes: ShiftQueue::new(200),
            y_axes: ShiftQueue::new(100),
            last_event: Instant::now(),
        }
    }
}

struct ShiftQueue {
    queue: VecDeque<i32>,
}

impl ShiftQueue {
    fn new(capacity: usize) -> Self {
        ShiftQueue {
            queue: VecDeque::from_iter(vec![0; capacity]),
        }
    }

    fn insert(&mut self, value: i32) {
        self.queue.pop_front();
        self.queue.push_back(value);
    }

    fn average(&self, factor: f64) -> i32 {
        const ALPHA: f64 = 0.7;

        let sum = *self.queue.back().unwrap() as f64 * ALPHA
            + self.queue.range(..(self.queue.capacity() - 1)).sum::<i32>() as f64 * (1.0 - ALPHA);

        ((sum / self.queue.capacity() as f64) * factor) as i32
    }
}

fn build_key_lookup() -> HashMap<String, KeyCode> {
    let mut key_lookup = HashMap::new();

    for (key_name, key_code) in MOUSE_BUTTONS {
        key_lookup.insert(key_name.to_string(), *key_code);
    }

    for (key_name, key_code) in ALPHABET_KEYS {
        key_lookup.insert(key_name.to_string(), *key_code);
    }

    for (key_name, key_code) in NUMBER_KEYS {
        key_lookup.insert(key_name.to_string(), *key_code);
    }

    for (key_name, key_code) in FUNCTION_KEYS {
        key_lookup.insert(key_name.to_string(), *key_code);
    }

    for (key_name, key_code) in SPECIAL_KEYS {
        key_lookup.insert(key_name.to_string(), *key_code);
    }

    for (key_name, key_code) in SPECIAL_KEYS {
        key_lookup.insert(key_name.to_string(), *key_code);
    }

    for (key_name, key_code) in KEYPAD_KEYS {
        key_lookup.insert(key_name.to_string(), *key_code);
    }

    for (key_name, key_code) in GAMEPAD_BUTTONS {
        key_lookup.insert(key_name.to_string(), *key_code);
    }

    key_lookup
}
