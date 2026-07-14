use std::{os::unix::io::AsRawFd, thread, time::Duration};

use anyhow::{Context, bail};
use clap::Parser;
use nix::fcntl::{FcntlArg, OFlag, fcntl};
use tabled::{
    builder::Builder,
    settings::{Alignment, Modify, Style, object::Columns},
};

mod cli;
mod config;
mod constant;
mod input_device;
mod mapper;
mod virtual_device;

fn main() -> anyhow::Result<()> {
    let command = cli::CliCommands::parse();

    let input_devices = input_device::discover_devices();
    if input_devices.is_empty() {
        bail!("no input devices were found");
    }

    let config = match command {
        cli::CliCommands::ListDevices => {
            let mut table_builder = Builder::new();
            table_builder.push_record(["Device Name", "Type"]);
            for input_device in input_devices {
                table_builder
                    .push_record([input_device.name, input_device.device_type.to_string()]);
            }

            let mut table = table_builder.build();
            table
                .with(Style::sharp())
                .with(Modify::new(Columns::one(1)).with(Alignment::center()));

            println!("{table}");

            return Ok(());
        }
        cli::CliCommands::Emulate { config } => config::Config::load(&config)?,
    };

    let mut virtual_pad = virtual_device::VirtualPad::new(&config.pad_name)
        .context("failed to create the virtual pad")?;

    let mut mapper = mapper::Mapper::new(&config);

    let mut input_devices: Vec<input_device::InputDevice> = input_devices
        .into_iter()
        .filter(|input_device| {
            let fd = input_device.device.as_raw_fd();

            let Ok(flags) = fcntl(fd, FcntlArg::F_GETFL) else {
                return false;
            };

            let flags = OFlag::from_bits_truncate(flags);
            if fcntl(fd, FcntlArg::F_SETFL(flags | OFlag::O_NONBLOCK)).is_err() {
                return false;
            };

            true
        })
        .collect();

    let mut virtual_keyboard = if config.emulate_other_keyboard_keys {
        input_devices
            .iter_mut()
            .for_each(|input_device| match input_device.device_type {
                input_device::DeviceType::Keyboard => input_device.device.grab().unwrap(),
                _ => (),
            });

        Some(
            virtual_device::VirtualKeyboard::new()
                .context("failed to create the virtual keyboard")?,
        )
    } else {
        None
    };

    loop {
        for input_device in &mut input_devices {
            let Ok(events) = input_device.device.fetch_events() else {
                continue;
            };

            for event in events {
                if let Err(error) = mapper.process_event(
                    &mut virtual_pad,
                    virtual_keyboard.as_mut(),
                    &input_device.name,
                    &event,
                ) {
                    println!("{error:?}");
                }
            }
        }

        thread::sleep(Duration::from_millis(1));

        if let Err(error) = mapper.tick(&mut virtual_pad, &mut input_devices) {
            println!("{error:?}");
        }
    }
}
