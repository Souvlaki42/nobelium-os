#![no_std]
#![no_main]

use core::panic::PanicInfo;

mod framebuffer;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

bootloader_api::entry_point!(kernel_main);

fn kernel_main(boot_info: &'static mut bootloader_api::BootInfo) -> ! {
    let Some(framebuffer) = boot_info.framebuffer.as_mut() else {
        panic!("No framebuffer available");
    };

    let color = framebuffer::Color {
        red: 255,
        green: 0,
        blue: 0,
    };

    for x in 0..200 {
        for y in 0..200 {
            if (x - 100) * (x - 100) + (y - 100) * (y - 100) <= 50 * 50 {
                framebuffer::set_pixel_in(framebuffer, framebuffer::Position { x, y }, color);
            }
        }
    }

    loop {}
}
