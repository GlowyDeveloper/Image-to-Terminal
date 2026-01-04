use std::{path::PathBuf, fmt::Write};
use image::DynamicImage;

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
    let mut img: DynamicImage = match image::open(path) {
        Ok(i) => i,
        Err(e) => {
            println!("Failed to open image: {}", e);
            return Err(());
        }
    };

    if conf.invert {
        img.invert();
    }
    if conf.grayscale {
        img = img.grayscale();
    }

    Ok(img)
}

fn image_to_text(img: DynamicImage, conf: &Config) {
    let mut last_fg: Option<[u8; 3]> = None;
    let mut last_bg: Option<[u8; 3]> = None;

    let img = img.into_rgb8();
    let buf = img.as_raw();

    let img_w = img.width() as f32;
    let img_h = img.height() as f32;

    let target_w = conf.width as f32;

    let mut target_h = if conf.height != 0 {
        conf.height as f32
    } else {
        (img_h / img_w) * target_w
    };

    let terminal_aspect = match conf.mode {
        Mode::Ascii => 0.5,
        _ => 1.0,
    };

    target_h /= terminal_aspect;

    let mut scale_x = target_w / img_w;
    let mut scale_y = target_h / img_h;

    match conf.scale {
        ScaleMode::Fit => {
            let s = scale_x.min(scale_y);
            scale_x = s;
            scale_y = s;
        }
        ScaleMode::Fill => {
            let s = scale_x.max(scale_y);
            scale_x = s;
            scale_y = s;
        }
        ScaleMode::Stretch => {}
    }

    let dst_w = (img_w * scale_x).round() as usize;
    let mut dst_h = (img_h * scale_y).round() as usize;

    if matches!(conf.mode, Mode::Half) {
        dst_h &= !1;
    }

    let src_w = img_w as usize;
    let src_h = img_h as usize;

    let sx = img_w / dst_w as f32;
    let sy = img_h / dst_h as f32;

    let idx = |x: usize, y: usize| (y * src_w + x) * 3;
    let estimated =
        dst_w * dst_h * match conf.mode {
            Mode::Half => 20,
            Mode::Full => 15,
            Mode::Ascii => 5,
        };

    let mut out = String::with_capacity(estimated);

    let mut y = 0;
    while y + 1 < dst_h {
        for x in 0..dst_w {
            let px = (x as f32 * sx) as usize;
            let py = (y as f32 * sy) as usize;

            let px = px.min(src_w - 1);
            let py = py.min(src_h - 1);

            let i = idx(px, py);
            let j = idx(px, (py + 1).min(src_h - 1));

            let top = [buf[i], buf[i + 1], buf[i + 2]];
            let bottom = [buf[j], buf[j + 1], buf[j + 2]];

            match conf.mode {
                Mode::Half => {
                    if last_fg != Some(top) {
                        let _ = write!(out, "\x1b[38;2;{};{};{}m", top[0], top[1], top[2]);
                        last_fg = Some(top);
                    }
                    if last_bg != Some(bottom) {
                        let _ = write!(out, "\x1b[48;2;{};{};{}m", bottom[0], bottom[1], bottom[2]);
                        last_bg = Some(bottom);
                    }

                    let _ = write!(out, "▀");
                }
                Mode::Full => {
                    if last_fg != Some(top) {
                        let _ = write!(out, "\x1b[38;2;{};{};{}m", top[0], top[1], top[2]);
                        last_fg = Some(top);
                    }

                    let _ = write!(out, "██");
                }
                Mode::Ascii => {
                    if last_fg != Some(top) {
                        let _ = write!(out, "\x1b[38;2;{};{};{}m", top[0], top[1], top[2]);
                        last_fg = Some(top);
                    }

                    let luminance =
                        (0.2126 * top[0] as f32 +
                        0.7152 * top[1] as f32 +
                        0.0722 * top[2] as f32) as u8;
                    const ASCII_RAMP: &[u8] = b"@%#*+=-:. ";
                    let idx = (luminance as usize * (ASCII_RAMP.len() - 1)) / 255;
                    let ch = ASCII_RAMP[idx] as char;
                    let _ = write!(out, "{ch}");
                }
            }
        }

        let _ = write!(out, "\x1b[0m\n");
        last_fg = None;
        last_bg = None;
        if matches!(conf.mode, Mode::Half | Mode::Ascii) {
            y += 2;
        } else {
            y += 1;
        }
    }

    print!("{}", out);
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        println!("\x1b[38;2;17;193;25mUSAGE:");
        println!("\x1b[0m./image_to_terminal.exe [path to image] [any optional flags]\n");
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
            let good_exts: [&str; 16] = ["avif", "bmp", "dds", "exr", "ff", "gif", "hdr", "ico", "jpeg", "png", "pnm", "qoi", "tga", "tiff", "webp", "jpg"];
            if !good_exts.contains(&ext.to_str().unwrap()) {
                println!("Extention {} is not allowed. Extention must be apart of this list:", ext.to_str().unwrap());
                println!("{:?}", good_exts);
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

    if args.iter().any(|a| a == "--grayscale") {
        conf.grayscale = true;
    }

    if args.iter().any(|a| a == "--invert") {
        conf.invert = true;
    }

    if let Some(arg) = args.iter().find(|a| a.starts_with("--mode")) {
        let splited: Vec<&str> = arg.split("=").collect();
        if splited[1] == "full" {
            conf.mode = Mode::Full;
            conf.width /= 2
        } else if matches!(splited[1], "ascii") {
            conf.mode = Mode::Ascii;
        } else if splited[1] == "half" {
            conf.mode = Mode::Half;
        }
    }

    if let Some(arg) = args.iter().find(|a| a.starts_with("--scale")) {
        let splited: Vec<&str> = arg.split("=").collect();
        if matches!(splited[1], "stretch") {
            conf.scale = ScaleMode::Stretch;
        } else if matches!(splited[1], "fill") {
            conf.scale = ScaleMode::Fill;
        } else {
            conf.scale = ScaleMode::Fit;
        }
    }

    let _ = create_image(path, &conf).map(|img| image_to_text(img, &conf));
}