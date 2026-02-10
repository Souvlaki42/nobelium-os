#![no_std]
#![no_main]

use core::panic::PanicInfo;

use bootloader_api::info::FrameBufferInfo;
use bootloader_x86_64_common::logger::LockedLogger;
use conquer_once::spin::OnceCell;

mod framebuffer;

pub(crate) static LOGGER: OnceCell<LockedLogger> = OnceCell::uninit();

pub(crate) fn init_logger(buffer: &'static mut [u8], info: FrameBufferInfo) {
    let logger = LOGGER.get_or_init(move || LockedLogger::new(buffer, info, true, false));
    log::set_logger(logger).expect("Logger already set");
    log::set_max_level(log::LevelFilter::Trace);
    log::info!("Hello, Kernel Mode!");
}

// TODO: std import in no std mode, I'll deal with it later
#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

bootloader_api::entry_point!(kernel_main);

fn kernel_main(boot_info: &'static mut bootloader_api::BootInfo) -> ! {
    let Some(framebuffer) = boot_info.framebuffer.as_mut() else {
        panic!("No framebuffer available");
    };

    let info = framebuffer.info();
    let raw_buffer = framebuffer.buffer_mut();

    init_logger(raw_buffer, info);

    loop {}
}
