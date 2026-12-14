#![no_std]
#![no_main]

use core::cell::RefCell;
use core::clone::Clone;
use core::module_path;
use core::option_env;
use core::default::Default;
use core::marker::Sized;

use cortex_m::asm::delay;

use crate::display::{DisplayStruct, DisplayStyle};
use crate::keyboard::{ OTHER_OPERATOR_KEYS, UNARY_OPERATOR_KEYS};
use crate::stack::Stack;

use {defmt_rtt as _, panic_probe as _};

use defmt::{info}; //enables info! for debugging; //, println

mod display;
// use display::DisplayStruct;
// use display::DisplayStyle;
use display_interface_spi::SPIInterface;

use embassy_embedded_hal::shared_bus::blocking::spi::SpiDeviceWithConfig;
use embassy_executor::Spawner;

use embassy_rp::block::ImageDef;
// 

use embassy_rp::spi::{Blocking, Spi};// ClkPin, Config, MisoPin, MosiPin,
use embassy_rp::{gpio,spi};
use embassy_rp::gpio::{Input, Level, Output, Pull};

use embassy_rp::peripherals::{SPI0};
use embassy_sync::blocking_mutex::Mutex;
use embassy_sync::blocking_mutex::raw::NoopRawMutex;

use embassy_time::{Delay, Timer};

use embedded_graphics::{Drawable, geometry::Point, mono_font::ascii::{FONT_6X10, FONT_7X13, FONT_9X18}, text::Text};// FONT_9X18_BOLD};
use embedded_graphics::mono_font::ascii::{ FONT_10X20};
use embedded_graphics::mono_font::MonoTextStyle;
use embedded_graphics::pixelcolor::BinaryColor;
use embedded_hal::delay;



// use heapless::String;
mod flash_led;
use flash_led::FlashLed;

mod keyboard;
use keyboard::{Keyboard, KeyName, ENTER_AND_EDIT_ENTRY_MODE, WORK_IN_ENTRY_MODE, BINARY_OPERATOR_KEYS};

mod eng_fmt;

mod line_edit;
use line_edit::LineEdit;

use st7565::GraphicsPageBuffer;
use st7565::displays::DOGL128_6;
use st7565::ST7565;
use st7565::modes::GraphicsMode;

mod stack;

use {defmt_rtt as _, panic_probe as _};

// Program metadata for `picotool info`.
// This isn't needed, but it's recomended to have these minimal entries.
#[unsafe(link_section = ".start_block")]
#[used]
pub static IMAGE_DEF: ImageDef = embassy_rp::block::ImageDef::secure_exe();
pub static PICOTOOL_ENTRIES: [embassy_rp::binary_info::EntryAddr; 4] = [
    embassy_rp::binary_info::rp_program_name!(c"Calculator"),
    embassy_rp::binary_info::rp_program_description!(
        c"A Reverse Polish Notation (RPN) calculator based on the HP42 or the HP32SII"
    ),
    embassy_rp::binary_info::rp_cargo_version!(),
    embassy_rp::binary_info::rp_program_build_attribute!(),
];

#[derive(Clone, Debug, Copy, PartialEq)]
pub enum State {
    Entry,
    Calculating,
}

#[embassy_executor::main]
async fn main (_spawner: Spawner) {
    let p = embassy_rp::init(Default::default());

    // Give a quick flash on the RP2350 LED to show that the device is alive.
    // let pico_led = &mut Output::new(p.PIN_25, Level::High);
    // {
    //     let flash_led = &mut FlashLed::new(pico_led, 20_000_000);
    //     flash_led.flash();
    // }
    // pico_led.set_level(Level::Low); // Turn off the LED after flashing


    let mut state: State;//=State::Entry;


    let mosi = p.PIN_19;
    let miso  = p.PIN_20;
    let display_cs = p.PIN_21;
    let clk = p.PIN_18;
    let reset  = p.PIN_28;
    let a0 = p.PIN_27;

    let mut reset = Output::new(reset, Level::Low);
    let a0 = Output::new(a0, Level::Low);   

    let display_config = spi::Config::default();

    let spi = Spi::new_blocking(p.SPI0, clk, mosi, miso, display_config.clone());
    let spi_bus: Mutex<NoopRawMutex, _> = Mutex::new(RefCell::new(spi));

    // let display_spi: SpiDeviceWithConfig<'_, NoopRawMutex, Spi<'_, SPI0, Blocking>, Output<'_>>=SpiDeviceWithConfig::new(&spi_bus, Output::new(display_cs, Level::High), display_config);
    let display_spi=SpiDeviceWithConfig::new(&spi_bus, Output::new(display_cs, Level::High), display_config);
    let display_interface: SPIInterface<SpiDeviceWithConfig<'_, NoopRawMutex, Spi<'_, SPI0, Blocking>, Output<'_>>, Output<'_>> = SPIInterface::new(display_spi, a0);
    
   
    let mut page_buffer = GraphicsPageBuffer::new();
    let mut display = st7565::ST7565::new(display_interface, DOGL128_6)
        .into_graphics_mode(&mut page_buffer);   
    display.reset(&mut reset, &mut Delay).unwrap();
    display.flush().unwrap();
    display.set_display_on(true).unwrap();


    // let a0 = Output::new(p.PIN_27, Level::Low);   
    // let display_config = spi::Config::default();

    // let spi = Spi::new_blocking(p.SPI0, p.PIN_18, p.PIN_19, p.PIN_20, display_config.clone());
    // let spi_bus: Mutex<NoopRawMutex, _> = Mutex::new(RefCell::new(spi));
    // let display_spi=SpiDeviceWithConfig::new(&spi_bus, Output::new(p.PIN_21, Level::High), display_config);
    // let display_interface: SPIInterface<SpiDeviceWithConfig<'_, NoopRawMutex, Spi<'_, SPI0, Blocking>, Output<'_>>, Output<'_>> = SPIInterface::new(display_spi, a0);
    // let mut page_buffer = GraphicsPageBuffer::new();
    // // let mut display: ST7565<SPIInterface<embassy_embedded_hal::shared_bus::blocking::spi::SpiDeviceWithConfig<'_, NoopRawMutex, embassy_rp::spi::Spi<'_, 
    // //             SPI0, embassy_rp::spi::Blocking>, Output<'_>>, Output<'_>>, DOGL128_6, GraphicsMode<'_, 128, 8>, 128, 64, 8> 
    // //             = st7565::ST7565::new(display_interface, DOGL128_6)
    // //     .into_graphics_mode(&mut page_buffer);       
    // let mut display = st7565::ST7565::new(display_interface, DOGL128_6)
    //     .into_graphics_mode(&mut page_buffer);   
    // let mut reset_pin = Output::new(p.PIN_28, Level::Low);

    // display.reset(&mut reset_pin, &mut Delay).unwrap();
    // display.flush().unwrap();
    // display.set_display_on(true).unwrap();

    let font = MonoTextStyle::new(&FONT_10X20, BinaryColor::On);
    let mut screen = Screen::new(&mut display);
    let _ = screen.draw();  

    info!("hello world");
    let _ = Text::new("Hello world", Point::new(0, 63), font).draw(&mut display);

    let _ = display.flush().unwrap();
    
    let stacknames_font = MonoTextStyle::new(&FONT_7X13, BinaryColor::On);
    let e_font = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);
    let number_style = DisplayStyle::E(3);
  
    let mut display = DisplayStruct::new(
        display, //: ST7565<SPIInterface<embassy_embedded_hal::shared_bus::blocking::spi::SpiDeviceWithConfig<'a, NoopRawMutex, embassy_rp::spi::Spi<'a, SPI0, embassy_rp::spi::Blocking>, Output<'a>>, Output<'a>>, DOGL128_6, GraphicsMode<'a, 128, 8>, 128, 64, 8>,
        reset,  
        font,// MonoTextStyle<'a, BinaryColor>,
        stacknames_font, //: MonoTextStyle<'a, BinaryColor>,
        e_font, //: MonoTextStyle<'a, BinaryColor>,
        number_style,
        // &mut stack_view
    );

    display.set_on(true);
    display.update_stack_display(None);
let _ = display.screen.flush();
    


    let mut keyboard = Keyboard::new(
        [
            Input::new(p.PIN_2, Pull::Down),
            Input::new(p.PIN_3, Pull::Down),
            Input::new(p.PIN_4, Pull::Down),
            Input::new(p.PIN_5, Pull::Down),
            Input::new(p.PIN_6, Pull::Down),
            Input::new(p.PIN_7, Pull::Down),
            Input::new(p.PIN_8, Pull::Down),
            Input::new(p.PIN_9, Pull::Down),
        ],
        [
            Output::new(p.PIN_10, Level::Low),
            Output::new(p.PIN_11, Level::Low),
            Output::new(p.PIN_12, Level::Low),
            Output::new(p.PIN_13, Level::Low),
            Output::new(p.PIN_14, Level::Low),
            Output::new(p.PIN_15, Level::Low),
        ],
    );

    // let mut _machine_state: State = State::Entry;
    // info!("before calculate");
    // let mut calculate : Calculate = Calculate::new(); 
    // info!("after calculate");

    display.set_number_style(DisplayStyle::E(3));
    // info!("after calculate and set number style");

    display.update_stack_display(None);     // Put out initial stack display - all zeros, no entry line
    let mut line_edit = LineEdit::new();
    // let mut previous_state: State = machine_state;

    // let mut skip_key = false;  // Can't remember why I wanted to do this?
    // let mut editing : bool = false;
    info!("before main loop");

    // flash_led::FlashLed::new()
    
    // // let mut entry_mode = false;
    // pico_led.set_level(Level::Low);
    // delay(30_000_000);
    // pico_led.set_level(Level::High);
    // delay(30_000_000);
    // pico_led.set_level(Level::Low);

    // ******************************************************************************************** //
    state = State::Calculating;
    // let mut orange_shift_active = false;    // Orange shift key is active

    let _ = display.screen.flush();
    loop{
        delay(1_000_000); //100E6 is about once per second
        let key = match keyboard.scan().await {
            Some(k) => k,
            None => continue,
        }; 
        info!("Key pressed {}", key);
        
        if key == KeyName::OnOff {
            display.set_on(!display.is_on());
            continue;
        }

        if state != State::Entry {             
            if ENTER_AND_EDIT_ENTRY_MODE.contains(key) {
                state = State::Entry;
                Stack::push_x();
                display.update_stack_display(None);

                // pico_led.set_level(Level::High);
                line_edit.clear();

                info!(">>>>  We're going to start number entry with {}",key);
            }
        }

        // Next: hitting anything stops entry, but now I need to take action
        // according to what is pressed. For example, Enter would push X,
        // duplicating it into Y 

        if state == State::Entry {
            if WORK_IN_ENTRY_MODE.contains(key) {
                line_edit.process_number_keys(key);
                display.update_stack_display(line_edit.get_entry_line().into());
            } else {
                info!("Leaving entry mode");
                state = State::Calculating;
                // pico_led.set_level(Level::Low);
                let line = line_edit.value();

                if line.is_some(){
                    Stack::set_x(line.unwrap());                    // Unwrap onto stack
                    stack::set_lastx(line.unwrap());            // Unwrap into last_x as well
                    display.update_stack_display(None);
                }
            }
        }

        // if state == State::Calculating{    
        //     if BINARY_OPERATOR_KEYS.contains(key){
        //         calculate.process_binary_operator(key);
        //     } else if UNARY_OPERATOR_KEYS.contains(key){
        //         calculate.process_unary_operator(key);
        //     } else if OTHER_OPERATOR_KEYS.contains(key){
        //         calculate.process_other_key(key)
        //     } else if key == KeyName::Enter{
        //         // let s = Stack::get_all();
        //         // info!("stack: x = {}, y = {}, z = {}, t = {}", s.0, s.1, s.2, s.3 );
        //         Stack::push_x();
        //         display.update_stack_display(None);
        //     } else if key == KeyName::Orange{
        //         info!("key is Orange: about to call usd in main --------- MIGHT BE ISSUE HERE");
        //         // display.set_shift(orange_shift_active);
        //         display.update_stack_display(None);
        //     } else {
        //         info!("Key: {} is not implemented yet", key)
        //     }
        //     display.update_stack_display(None);
        // }
    }
        
}


pub struct Screen<'display, 'a> {
    display: &'display mut ST7565::<SPIInterface<SpiDeviceWithConfig<'a, NoopRawMutex, Spi<'a, embassy_rp::peripherals::SPI0, Blocking>, Output<'a>>, Output<'a>>, DOGL128_6, GraphicsMode<'a, 128, 8>, 128, 64, 8>
}

impl<'display, 'a> Screen<'display, 'a> {
    pub fn new(display: &'display mut ST7565<SPIInterface<SpiDeviceWithConfig<'a, NoopRawMutex, Spi<'a, 
            embassy_rp::peripherals::SPI0, Blocking>, Output<'a>>, Output<'a>>, DOGL128_6, GraphicsMode<'a, 
            128, 8>, 128, 64, 8>) -> Self {
        Screen::<'display, 'a> {
            display: display,  
        }
    }

    pub fn draw(&mut self,)-> Result<(), core::convert::Infallible >{// mut disp: ST7565<SPIInterface<SpiDeviceWithConfig<'_, NoopRawMutex, Spi<'_, SPI0, Blocking>, Output<'_>>,
            // Output<'_>>, DOGL128_6, GraphicsMode<'_, 128, 8>, 128, 64, 8>)-> Result<(), core::convert::Infallible >
    
        use embedded_graphics::prelude::*;
        use embedded_graphics::primitives::{Circle, PrimitiveStyle, Rectangle};
        use embedded_graphics::mono_font::{ascii::FONT_10X20, MonoTextStyle};
        use embedded_graphics::text::Text;
        use embedded_graphics::pixelcolor::BinaryColor;

        // Draw content
        let _ =Circle::new(Point::new(106, 6), 20)
            .into_styled(PrimitiveStyle::with_stroke(BinaryColor::On, 1))
            .draw( self.display);
        let _ =Rectangle::new(Point::new(106, 6), Size::new(20, 20))
            .into_styled(PrimitiveStyle::with_stroke(BinaryColor::On, 2))
            .draw(self.display)?;
        let font = MonoTextStyle::new(&FONT_10X20, BinaryColor::On);

        // 10x20 text (which is 8x13 pixels) - good size for 4 lines, probably just a good size 
        // We have 64 lines in display: font is 13 high, so four lines is 52, which leaves 12 for 3 gaps, gaps are 4.
        let _ = Text::new("11.1111345", Point::new(0, 12), font).draw(self.display)?;
        let _ = Text::new("123.4567", Point::new(0, 29), font).draw(self.display)?;
        let _ = Text::new("34.5678", Point::new(0, 46), font).draw(self.display)?;
        let _ = Text::new("12.345E3", Point::new(0, 63), font).draw(self.display)?;

        let _ =self.display.flush();
        Ok(())
    }
}

        
