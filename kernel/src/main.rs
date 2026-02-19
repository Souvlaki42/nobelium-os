#![no_std]
#![no_main]
#![feature(abi_x86_interrupt)]

use core::panic::PanicInfo;

use bootloader_api::info::FrameBufferInfo;
use bootloader_x86_64_common::logger::LockedLogger;
use conquer_once::spin::OnceCell;

mod framebuffer;
mod gdt;
mod interrupts;

const MASK1_ENABLE_IRQ_0_1: u8 = 0xFC;
const MASK2_ALL_MASKED: u8 = 0xFF;

pub(crate) static LOGGER: OnceCell<LockedLogger> = OnceCell::uninit();

pub(crate) fn init_logger(buffer: &'static mut [u8], info: FrameBufferInfo) {
    let logger = LOGGER.get_or_init(move || LockedLogger::new(buffer, info, true, false));
    log::set_logger(logger).expect("Logger already set");
    log::set_max_level(log::LevelFilter::Trace);
    log::info!("Hello, from the kernel!");
}

pub fn init() {
    gdt::init();
    interrupts::init_idt();
    unsafe {
        interrupts::PICS.lock().initialize();
        interrupts::PICS
            .lock()
            .write_masks(MASK1_ENABLE_IRQ_0_1, MASK2_ALL_MASKED);
    };
    x86_64::instructions::interrupts::enable();
}

pub fn hlt_loop() -> ! {
    loop {
        x86_64::instructions::hlt();
    }
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    log::error!("{}", info);
    hlt_loop()
}

bootloader_api::entry_point!(kernel_main);

fn kernel_main(boot_info: &'static mut bootloader_api::BootInfo) -> ! {
    let Some(framebuffer) = boot_info.framebuffer.as_mut() else {
        hlt_loop() // Can't do much without a framebuffer
    };

    let info = framebuffer.info();
    let raw_buffer = framebuffer.buffer_mut();

    init_logger(raw_buffer, info);

    init();

    hlt_loop()
}
