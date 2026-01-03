use std::path::PathBuf;
use image::{DynamicImage, GenericImageView, Pixel};

#[derive(PartialEq)]
enum Mode {
    Full,
    Half,
    Ascii
}

#[derive(PartialEq)]
enum ScaleMode {
    Fit,
    Fill,
    Stretch
}

struct Config {
    grayscale: bool,
    invert: bool,
    mode: Mode,
    scale: ScaleMode,
    width: u32,
    height: u32,
}

impl Config {
    fn default() -> Self {
        let (term_width, _) = term_size::dimensions().unwrap();
        Config { grayscale: false, invert: false, mode: Mode::Half, scale: ScaleMode::Fit, width: term_width as u32, height: 0 }
    }
}

fn create_image(path: PathBuf, conf: &Config) -> Result<DynamicImage, ()> {
    let img: DynamicImage = match image::open(path) {
        Ok(i) => i,
        Err(e) => {
            println!("Failed to open image: {}", e);
            return Err(());
        }
    };

    let (img_w, img_h) = img.dimensions();
    let target_w: f32 = conf.width as f32;

    let mut target_h: f32 = if conf.height != 0 { conf.height as f32 } else { (img_h as f32 / img_w as f32) * target_w };

    let terminal_aspect = match conf.mode {
        Mode::Half => 0.5,
        Mode::Full => 1.0,
        Mode::Ascii => 0.5,
    };

    target_h /= terminal_aspect;

    let mut scale_x: f32 = target_w / img_w as f32;
    let mut scale_y: f32 = target_h / img_h as f32;

    match conf.scale {
        ScaleMode::Fit => {
            let scale: f32 = scale_x.min(scale_y);
            scale_x = scale;
            scale_y = scale;
        }
        ScaleMode::Fill => {
            let scale: f32 = scale_x.max(scale_y);
            scale_x = scale;
            scale_y = scale;
        }
        ScaleMode::Stretch => {}
    }

    let target_width: u32 = (img_w as f32 * scale_x).round() as u32;
    let target_height: u32 = (img_h as f32 * scale_y).round() as u32;

    let mut edited_img: DynamicImage = img.resize_exact(
        target_width,
        target_height,
        image::imageops::FilterType::Nearest,
    );

    if conf.invert {
        edited_img.invert();
    }
    if conf.grayscale {
        edited_img = edited_img.grayscale();
    }

    Ok(edited_img)
}

fn image_to_text(img: DynamicImage, conf: &Config) {
    let mut last_fg: Option<[u8; 3]> = None;
    let mut last_bg: Option<[u8; 3]> = None;
    let mut y = 0;

    while y + 1 < img.height() {
        for x in 0..img.width() {
            let top: [u8; 3] = img.get_pixel(x, y).to_rgb().0;
            let bottom: [u8; 3] = img.get_pixel(x, y + 1).to_rgb().0;

            match conf.mode {
                Mode::Half => {
                    if last_fg != Some(top) {
                        print!("\x1b[38;2;{};{};{}m", top[0], top[1], top[2]);
                        last_fg = Some(top);
                    }
                    if last_bg != Some(bottom) {
                        print!("\x1b[48;2;{};{};{}m", bottom[0], bottom[1], bottom[2]);
                        last_bg = Some(bottom);
                    }

                    print!("▀");
                }
                Mode::Full => {
                    if last_fg != Some(top) {
                        print!("\x1b[38;2;{};{};{}m", top[0], top[1], top[2]);
                        last_fg = Some(top);
                    }

                    print!("██");
                }
                Mode::Ascii => {
                    if last_fg != Some(top) {
                        print!("\x1b[38;2;{};{};{}m", top[0], top[1], top[2]);
                        last_fg = Some(top);
                    }

                    let color = ((top[0] as f32 + top[1] as f32 + top[2] as f32) / 3.0) as u8;
                    if color < 25 {
                        print!(".");
                    } else if color >= 25 && color < 75 {
                        print!(":");
                    } else if color >= 75 && color < 100 {
                        print!("-");
                    } else if color >= 100 && color < 125 {
                        print!("=");
                    } else if color >= 125 && color < 150 {
                        print!("+");
                    } else if color >= 150 && color < 175 {
                        print!("*");
                    } else if color >= 175 && color < 225 {
                        print!("#");
                    } else if color >= 225 {
                        print!("@");
                    }
                }
            }
        }

        print!("\x1b[0m\n");
        last_fg = None;
        last_bg = None;
        if conf.mode == Mode::Full {
            y += 1;
        } else {
            y += 2;
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        println!("\x1b[38;2;17;193;25mUSAGE:");
        println!("\x1b[0mImageToTerminal.exe [path to image] [any optional flags]\n");
        println!("\x1b[38;2;17;193;25mOPTIONAL FLAGS: ");
        println!("\x1b[38;2;17;25;255m--grayscale                      \x1b[0mTurns your image grayscale");
        println!("\x1b[38;2;17;25;255m--invert                         \x1b[0mInverts the colors of your image");
        println!("\x1b[38;2;17;25;255m--mode=[half/full/ascii]         \x1b[0mChanges the output of your image");
        println!("\x1b[38;2;17;25;255m--scale=[fit/fill/stretch]       \x1b[0mScales your image");
        println!("\x1b[38;2;17;25;255m--width=[number]                 \x1b[0mSets a custom width to the outputed image.");
        println!("\x1b[38;2;17;25;255m--height=[number]                \x1b[0mSets a custom height to the outputed image.");

        return;
    }

    let path: PathBuf = PathBuf::from(&args[1]);
    if !path.exists() {
        println!("File does not exist.");
        return;
    }
    let (_, options) = args.split_at(2);

    match path.extension() {
        None => {
            println!("Failed to get the files extention");
            return;
        },
        Some(ext) => {
            let good_exts: Vec<&str> = vec!["avif", "bmp", "dds", "exr", "ff", "gif", "hdr", "ico", "jpeg", "png", "pnm", "qoi", "tga", "tiff", "webp"];
            if !good_exts.contains(&ext.to_str().unwrap()) {
                println!("Extention {} is not allowed. Extention must be png or jpeg.", ext.to_str().unwrap());
                return;
            }
        }
    }

    let mut conf = Config::default();

    if let Some(arg) = options.iter().find(|a| a.starts_with("--width")) {
        let splited: Vec<&str> = arg.split("=").collect();
        conf.width = splited[1].parse::<u32>().unwrap_or({
            let (term_width, _) = term_size::dimensions().unwrap();
            term_width as u32
        });
    }

    if let Some(arg) = options.iter().find(|a| a.starts_with("--height")) {
        let splited: Vec<&str> = arg.split("=").collect();

        match splited[1].parse::<u32>() {
            Ok(i) => {
                conf.height = i;
            },
            Err(_) => {
                conf.height = 0;
            }
        }
    }

    if args.contains(&"--grayscale".to_string()) {
        conf.grayscale = true;
    }

    if args.contains(&"--invert".to_string()) {
        conf.invert = true;
    }

    if let Some(arg) = args.iter().find(|a| a.starts_with("--mode")) {
        let splited: Vec<&str> = arg.split("=").collect();
        if splited[1] == "full" {
            conf.mode = Mode::Full;
            conf.width /= 2
        } else if splited[1] == "ascii" {
            conf.mode = Mode::Ascii;
        } else if splited[1] == "half" {
            conf.mode = Mode::Half;
        }
    }

    if let Some(arg) = args.iter().find(|a| a.starts_with("--scale")) {
        let splited: Vec<&str> = arg.split("=").collect();
        if splited[1] == "fit" {
            conf.scale = ScaleMode::Fit;
        } else if splited[1] == "fill" {
            conf.scale = ScaleMode::Fill;
        } else if splited[1] == "stretch" {
            conf.scale = ScaleMode::Stretch;
        }
    }

    let _ = create_image(path, &conf).map(|img| image_to_text(img, &conf));
}