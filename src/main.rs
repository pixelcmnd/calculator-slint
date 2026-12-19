use calculator_slint::*;
use std::error::Error;

slint::include_modules!();

// window width - layout padding and display inset on both sides
const DISPLAY_WIDTH_PX: f32 = 280.0 - 2.0 * 8.0 - 2.0 * 8.0;
const MAX_DISPLAY_CHARS: usize = 22;
// approx width of a monospace char relative to the font size
const CHARACTER_WIDTH_RATIO: f32 = 0.68;
const MIN_FONT_SIZE: f32 = 16.0;
const MAX_FONT_SIZE: f32 = 60.0;
const ERROR_FONT_SIZE: f32 = 48.0;

fn update_display(ui: &MainWindow, calculator: &Calculator) {
    let display = calculator.display_text();
    let length = display.chars().count();

    // keep most recent input visible once display reaches its minimum size
    let display = if length > MAX_DISPLAY_CHARS {
        let tail: String = display
            .chars()
            .skip(length - (MAX_DISPLAY_CHARS - 1))
            .collect();
        format!("…{tail}")
    } else {
        display
    };

    let size = (DISPLAY_WIDTH_PX / (display.chars().count().max(1) as f32 * CHARACTER_WIDTH_RATIO))
        .clamp(MIN_FONT_SIZE, MAX_FONT_SIZE);
    ui.set_display_font_size(size);
    ui.set_display(display.into());
}

fn main() -> Result<(), Box<dyn Error>> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    let ui = MainWindow::new()?;

    let mut calculator = Calculator::new();
    let mut has_error = false;

    let ui_handle = ui.as_weak();
    ui.on_key_pressed(move |key| {
        if let Some(ui) = ui_handle.upgrade() {
            log::debug!("Key pressed: {key}");
            if has_error && key != "C" && key != "CC" {
                calculator = Calculator::new();
            }
            has_error = false;
            if let Err(err) = calculator.press_key(&key) {
                log::warn!("Could not process key {key}: {err}");
                has_error = true;
            }
            log::trace!("Current sequence: {calculator:#?}");
            if has_error {
                ui.set_display_font_size(ERROR_FONT_SIZE);
                ui.set_display("Error".into());
            } else {
                update_display(&ui, &calculator);
            }
        }
    });

    ui.run()?;

    Ok(())
}
