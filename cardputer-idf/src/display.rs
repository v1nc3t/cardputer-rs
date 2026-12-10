use core::fmt;

use embedded_graphics::mono_font::{MonoFont, MonoTextStyleBuilder, ascii::FONT_6X10};
use embedded_graphics::pixelcolor::Rgb565;
use embedded_graphics::prelude::*;
use embedded_graphics::primitives::{
    Circle, Line, PrimitiveStyle, Rectangle, RoundedRectangle, Triangle,
};
use embedded_graphics::text::{Alignment, Baseline, Text, TextStyleBuilder};
use esp_idf_svc::hal::delay::FreeRtos;
use esp_idf_svc::hal::gpio::{AnyIOPin, Gpio33, Gpio34, Gpio35, Gpio36, Gpio37, Gpio38};
use esp_idf_svc::hal::gpio::{Output, PinDriver};
use esp_idf_svc::hal::ledc::config::TimerConfig;
use esp_idf_svc::hal::ledc::{CHANNEL0, LedcDriver, LedcTimerDriver, TIMER0};
use esp_idf_svc::hal::spi::{SPI3, SpiConfig, SpiDeviceDriver, SpiDriver, SpiDriverConfig};
use esp_idf_svc::hal::units::Hertz;
use esp_idf_svc::sys::EspError;
use mipidsi::interface::SpiInterface;
use mipidsi::models::ST7789;
use mipidsi::options::{ColorInversion, Orientation, Rotation};

type Spi = SpiDeviceDriver<'static, SpiDriver<'static>>;
type Panel = mipidsi::Display<
    SpiInterface<'static, Spi, PinDriver<'static, Output>>,
    ST7789,
    PinDriver<'static, Output>,
>;
type PanelError = <Panel as DrawTarget>::Error;

const fn rgb565(v: u16) -> Rgb565 {
    Rgb565::new((v >> 11) as u8, ((v >> 5) & 0x3F) as u8, (v & 0x1F) as u8)
}

pub const fn color565(r: u8, g: u8, b: u8) -> Rgb565 {
    Rgb565::new(r >> 3, g >> 2, b >> 3)
}

pub const TFT_BLACK: Rgb565 = rgb565(0x0000);
pub const TFT_NAVY: Rgb565 = rgb565(0x000F);
pub const TFT_DARKGREEN: Rgb565 = rgb565(0x03E0);
pub const TFT_DARKCYAN: Rgb565 = rgb565(0x03EF);
pub const TFT_MAROON: Rgb565 = rgb565(0x7800);
pub const TFT_PURPLE: Rgb565 = rgb565(0x780F);
pub const TFT_OLIVE: Rgb565 = rgb565(0x7BE0);
pub const TFT_LIGHTGREY: Rgb565 = rgb565(0xD69A);
pub const TFT_DARKGREY: Rgb565 = rgb565(0x7BEF);
pub const TFT_BLUE: Rgb565 = rgb565(0x001F);
pub const TFT_GREEN: Rgb565 = rgb565(0x07E0);
pub const TFT_CYAN: Rgb565 = rgb565(0x07FF);
pub const TFT_RED: Rgb565 = rgb565(0xF800);
pub const TFT_MAGENTA: Rgb565 = rgb565(0xF81F);
pub const TFT_YELLOW: Rgb565 = rgb565(0xFFE0);
pub const TFT_WHITE: Rgb565 = rgb565(0xFFFF);
pub const TFT_ORANGE: Rgb565 = rgb565(0xFDA0);
pub const TFT_GREENYELLOW: Rgb565 = rgb565(0xB7E0);
pub const TFT_PINK: Rgb565 = rgb565(0xFE19);
pub const TFT_BROWN: Rgb565 = rgb565(0x9A60);
pub const TFT_GOLD: Rgb565 = rgb565(0xFEA0);
pub const TFT_SILVER: Rgb565 = rgb565(0xC618);
pub const TFT_SKYBLUE: Rgb565 = rgb565(0x867D);
pub const TFT_VIOLET: Rgb565 = rgb565(0x915C);

pub const BLACK: Rgb565 = TFT_BLACK;
pub const NAVY: Rgb565 = TFT_NAVY;
pub const DARKGREEN: Rgb565 = TFT_DARKGREEN;
pub const DARKCYAN: Rgb565 = TFT_DARKCYAN;
pub const MAROON: Rgb565 = TFT_MAROON;
pub const PURPLE: Rgb565 = TFT_PURPLE;
pub const OLIVE: Rgb565 = TFT_OLIVE;
pub const LIGHTGREY: Rgb565 = TFT_LIGHTGREY;
pub const DARKGREY: Rgb565 = TFT_DARKGREY;
pub const BLUE: Rgb565 = TFT_BLUE;
pub const GREEN: Rgb565 = TFT_GREEN;
pub const CYAN: Rgb565 = TFT_CYAN;
pub const RED: Rgb565 = TFT_RED;
pub const MAGENTA: Rgb565 = TFT_MAGENTA;
pub const YELLOW: Rgb565 = TFT_YELLOW;
pub const WHITE: Rgb565 = TFT_WHITE;
pub const ORANGE: Rgb565 = TFT_ORANGE;
pub const GREENYELLOW: Rgb565 = TFT_GREENYELLOW;
pub const PINK: Rgb565 = TFT_PINK;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextDatum {
    #[default]
    TopLeft,
    TopCenter,
    TopRight,
    MiddleLeft,
    MiddleCenter,
    MiddleRight,
    BottomLeft,
    BottomCenter,
    BottomRight,
    BaselineLeft,
    BaselineCenter,
    BaselineRight,
}

impl TextDatum {
    fn split(self) -> (Alignment, Baseline) {
        use TextDatum::*;
        let alignment = match self {
            TopLeft | MiddleLeft | BottomLeft | BaselineLeft => Alignment::Left,
            TopCenter | MiddleCenter | BottomCenter | BaselineCenter => Alignment::Center,
            TopRight | MiddleRight | BottomRight | BaselineRight => Alignment::Right,
        };
        let baseline = match self {
            TopLeft | TopCenter | TopRight => Baseline::Top,
            MiddleLeft | MiddleCenter | MiddleRight => Baseline::Middle,
            BottomLeft | BottomCenter | BottomRight => Baseline::Bottom,
            BaselineLeft | BaselineCenter | BaselineRight => Baseline::Alphabetic,
        };
        (alignment, baseline)
    }
}

pub struct Display {
    panel: Panel,
    backlight: LedcDriver<'static>,
    brightness: u8,
    rotation: u8,
    cursor_x: i32,
    cursor_y: i32,
    text_color: Rgb565,
    text_bg: Option<Rgb565>,
    text_size: u8,
    text_datum: TextDatum,
    text_wrap: bool,
    font: &'static MonoFont<'static>,
}

pub(crate) struct DisplayPins {
    pub sclk: Gpio36<'static>,
    pub mosi: Gpio35<'static>,
    pub cs: Gpio37<'static>,
    pub dc: Gpio34<'static>,
    pub rst: Gpio33<'static>,
    pub backlight: Gpio38<'static>,
}

impl Display {
    pub(crate) fn new(
        spi: SPI3<'static>,
        pins: DisplayPins,
        timer: TIMER0<'static>,
        channel: CHANNEL0<'static>,
    ) -> Result<Self, EspError> {
        let driver = SpiDriver::new(
            spi,
            pins.sclk,
            pins.mosi,
            Option::<AnyIOPin>::None,
            &SpiDriverConfig::new(),
        )?;
        let spi = SpiDeviceDriver::new(
            driver,
            Some(pins.cs),
            &SpiConfig::new().baudrate(Hertz(40_000_000)),
        )?;
        let buffer = Box::leak(Box::new([0u8; 512]));
        let di = SpiInterface::new(spi, PinDriver::output(pins.dc)?, buffer);
        let panel = mipidsi::Builder::new(ST7789, di)
            .reset_pin(PinDriver::output(pins.rst)?)
            .display_size(135, 240)
            .display_offset(52, 40)
            .invert_colors(ColorInversion::Inverted)
            .orientation(Orientation::new().rotate(Rotation::Deg90))
            .init(&mut FreeRtos)
            .map_err(|_| EspError::from_infallible::<{ esp_idf_svc::sys::ESP_FAIL }>())?;

        let timer = LedcTimerDriver::new(timer, &TimerConfig::new().frequency(Hertz(256)))?;
        let backlight = LedcDriver::new(channel, timer, pins.backlight)?;

        let mut display = Self {
            panel,
            backlight,
            brightness: 0,
            rotation: 1,
            cursor_x: 0,
            cursor_y: 0,
            text_color: TFT_WHITE,
            text_bg: None,
            text_size: 1,
            text_datum: TextDatum::TopLeft,
            text_wrap: true,
            font: &FONT_6X10,
        };
        display.clear();
        display.set_brightness(127);
        Ok(display)
    }

    pub fn width(&self) -> i32 {
        self.size().width as i32
    }

    pub fn height(&self) -> i32 {
        self.size().height as i32
    }

    pub fn get_rotation(&self) -> u8 {
        self.rotation
    }

    /// 1 and 3 are landscape, 0 and 2 are portrait.
    pub fn set_rotation(&mut self, r: u8) {
        let r = r & 3;
        let rotation = [
            Rotation::Deg0,
            Rotation::Deg90,
            Rotation::Deg180,
            Rotation::Deg270,
        ][r as usize];
        if self
            .panel
            .set_orientation(Orientation::new().rotate(rotation))
            .is_ok()
        {
            self.rotation = r;
        }
    }

    pub fn get_brightness(&self) -> u8 {
        self.brightness
    }

    pub fn set_brightness(&mut self, brightness: u8) {
        const OFFSET: u32 = 16;
        self.brightness = brightness;
        let level = if brightness == 0 {
            0
        } else {
            OFFSET + brightness as u32 * (255 - OFFSET) / 255
        };
        let duty = level * self.backlight.get_max_duty() / 255;
        let _ = self.backlight.set_duty(duty);
    }

    pub fn sleep(&mut self) {
        let _ = self.backlight.set_duty(0);
    }

    pub fn wakeup(&mut self) {
        self.set_brightness(self.brightness);
    }

    pub fn clear(&mut self) {
        self.fill_screen(TFT_BLACK);
    }

    pub fn fill_screen(&mut self, color: Rgb565) {
        let _ = self.panel.clear(color);
    }

    pub fn draw_pixel(&mut self, x: i32, y: i32, color: Rgb565) {
        let _ = Pixel(Point::new(x, y), color).draw(&mut self.panel);
    }

    pub fn draw_fast_vline(&mut self, x: i32, y: i32, h: i32, color: Rgb565) {
        self.fill_rect(x, y, 1, h, color);
    }

    pub fn draw_fast_hline(&mut self, x: i32, y: i32, w: i32, color: Rgb565) {
        self.fill_rect(x, y, w, 1, color);
    }

    pub fn draw_line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, color: Rgb565) {
        let line = Line::new(Point::new(x0, y0), Point::new(x1, y1));
        let _ = line
            .into_styled(PrimitiveStyle::with_stroke(color, 1))
            .draw(&mut self.panel);
    }

    pub fn draw_rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: Rgb565) {
        let _ = rect(x, y, w, h)
            .into_styled(PrimitiveStyle::with_stroke(color, 1))
            .draw(&mut self.panel);
    }

    pub fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: Rgb565) {
        let area = rect(x, y, w, h).intersection(&self.bounding_box());
        let _ = self.panel.fill_solid(&area, color);
    }

    pub fn draw_round_rect(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, color: Rgb565) {
        let shape = RoundedRectangle::with_equal_corners(rect(x, y, w, h), size(r, r));
        let _ = shape
            .into_styled(PrimitiveStyle::with_stroke(color, 1))
            .draw(&mut self.panel);
    }

    pub fn fill_round_rect(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, color: Rgb565) {
        let shape = RoundedRectangle::with_equal_corners(rect(x, y, w, h), size(r, r));
        let _ = shape
            .into_styled(PrimitiveStyle::with_fill(color))
            .draw(&mut self.panel);
    }

    pub fn draw_circle(&mut self, x: i32, y: i32, r: i32, color: Rgb565) {
        let _ = circle(x, y, r)
            .into_styled(PrimitiveStyle::with_stroke(color, 1))
            .draw(&mut self.panel);
    }

    pub fn fill_circle(&mut self, x: i32, y: i32, r: i32, color: Rgb565) {
        let _ = circle(x, y, r)
            .into_styled(PrimitiveStyle::with_fill(color))
            .draw(&mut self.panel);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_triangle(
        &mut self,
        x0: i32,
        y0: i32,
        x1: i32,
        y1: i32,
        x2: i32,
        y2: i32,
        color: Rgb565,
    ) {
        let _ = triangle(x0, y0, x1, y1, x2, y2)
            .into_styled(PrimitiveStyle::with_stroke(color, 1))
            .draw(&mut self.panel);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn fill_triangle(
        &mut self,
        x0: i32,
        y0: i32,
        x1: i32,
        y1: i32,
        x2: i32,
        y2: i32,
        color: Rgb565,
    ) {
        let _ = triangle(x0, y0, x1, y1, x2, y2)
            .into_styled(PrimitiveStyle::with_fill(color))
            .draw(&mut self.panel);
    }

    pub fn set_cursor(&mut self, x: i32, y: i32) {
        self.cursor_x = x;
        self.cursor_y = y;
    }

    pub fn get_cursor_x(&self) -> i32 {
        self.cursor_x
    }

    pub fn get_cursor_y(&self) -> i32 {
        self.cursor_y
    }

    pub fn set_text_color(&mut self, color: Rgb565) {
        self.text_color = color;
        self.text_bg = None;
    }

    pub fn set_text_color_bg(&mut self, color: Rgb565, bg: Rgb565) {
        self.text_color = color;
        self.text_bg = Some(bg);
    }

    pub fn set_text_size(&mut self, size: u8) {
        self.text_size = size.max(1);
    }

    pub fn get_text_size(&self) -> u8 {
        self.text_size
    }

    pub fn set_text_datum(&mut self, datum: TextDatum) {
        self.text_datum = datum;
    }

    pub fn get_text_datum(&self) -> TextDatum {
        self.text_datum
    }

    pub fn set_text_wrap(&mut self, wrap: bool) {
        self.text_wrap = wrap;
    }

    pub fn set_font(&mut self, font: &'static MonoFont<'static>) {
        self.font = font;
    }

    pub fn font_height(&self) -> i32 {
        self.font.character_size.height as i32 * self.text_size as i32
    }

    pub fn text_width(&self, text: &str) -> i32 {
        text.chars().count() as i32 * self.char_width()
    }

    /// Draws `text` at (x, y), placed by the text datum. Returns its width.
    pub fn draw_string(&mut self, text: &str, x: i32, y: i32) -> i32 {
        self.draw_text(text, Point::new(x, y), self.text_datum);
        self.text_width(text)
    }

    pub fn print(&mut self, text: &str) {
        let mut buf = [0u8; 4];
        for c in text.chars() {
            if c == '\n' {
                self.new_line();
                continue;
            }
            let w = self.char_width();
            if self.text_wrap && self.cursor_x + w > self.width() {
                self.new_line();
            }
            let at = Point::new(self.cursor_x, self.cursor_y);
            self.draw_text(c.encode_utf8(&mut buf), at, TextDatum::TopLeft);
            self.cursor_x += w;
        }
    }

    pub fn println(&mut self, text: &str) {
        self.print(text);
        self.new_line();
    }

    fn new_line(&mut self) {
        self.cursor_x = 0;
        self.cursor_y += self.font_height();
    }

    fn char_width(&self) -> i32 {
        (self.font.character_size.width + self.font.character_spacing) as i32
            * self.text_size as i32
    }

    fn draw_text(&mut self, text: &str, at: Point, datum: TextDatum) {
        let mut style = MonoTextStyleBuilder::new()
            .font(self.font)
            .text_color(self.text_color);
        if let Some(bg) = self.text_bg {
            style = style.background_color(bg);
        }
        let (alignment, baseline) = datum.split();
        let text_style = TextStyleBuilder::new()
            .alignment(alignment)
            .baseline(baseline)
            .build();
        let text = Text::with_text_style(text, at, style.build(), text_style);
        let _ = if self.text_size == 1 {
            text.draw(&mut self.panel).map(drop)
        } else {
            text.draw(&mut Scaled {
                panel: &mut self.panel,
                origin: at,
                scale: self.text_size as i32,
            })
            .map(drop)
        };
    }
}

impl fmt::Write for Display {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.print(s);
        Ok(())
    }
}

impl OriginDimensions for Display {
    fn size(&self) -> Size {
        self.panel.size()
    }
}

impl DrawTarget for Display {
    type Color = Rgb565;
    type Error = PanelError;

    fn draw_iter<I>(&mut self, pixels: I) -> Result<(), Self::Error>
    where
        I: IntoIterator<Item = Pixel<Self::Color>>,
    {
        self.panel.draw_iter(pixels)
    }

    fn fill_contiguous<I>(&mut self, area: &Rectangle, colors: I) -> Result<(), Self::Error>
    where
        I: IntoIterator<Item = Self::Color>,
    {
        self.panel.fill_contiguous(area, colors)
    }

    fn fill_solid(&mut self, area: &Rectangle, color: Self::Color) -> Result<(), Self::Error> {
        self.panel.fill_solid(area, color)
    }

    fn clear(&mut self, color: Self::Color) -> Result<(), Self::Error> {
        self.panel.clear(color)
    }
}

struct Scaled<'a> {
    panel: &'a mut Panel,
    origin: Point,
    scale: i32,
}

impl OriginDimensions for Scaled<'_> {
    fn size(&self) -> Size {
        self.panel.size()
    }
}

impl DrawTarget for Scaled<'_> {
    type Color = Rgb565;
    type Error = PanelError;

    fn draw_iter<I>(&mut self, pixels: I) -> Result<(), Self::Error>
    where
        I: IntoIterator<Item = Pixel<Self::Color>>,
    {
        let bounds = self.panel.bounding_box();
        for Pixel(p, color) in pixels {
            let top_left = self.origin + (p - self.origin) * self.scale;
            let area = Rectangle::new(top_left, size(self.scale, self.scale)).intersection(&bounds);
            self.panel.fill_solid(&area, color)?;
        }
        Ok(())
    }
}

fn size(w: i32, h: i32) -> Size {
    Size::new(w.max(0) as u32, h.max(0) as u32)
}

fn rect(x: i32, y: i32, w: i32, h: i32) -> Rectangle {
    Rectangle::new(Point::new(x, y), size(w, h))
}

fn circle(x: i32, y: i32, r: i32) -> Circle {
    Circle::with_center(Point::new(x, y), (r.max(0) * 2 + 1) as u32)
}

fn triangle(x0: i32, y0: i32, x1: i32, y1: i32, x2: i32, y2: i32) -> Triangle {
    Triangle::new(Point::new(x0, y0), Point::new(x1, y1), Point::new(x2, y2))
}
