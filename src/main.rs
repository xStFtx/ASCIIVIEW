use clap::Parser;
use colored::Colorize;
use image::imageops::FilterType;

const ASCII_CHARS: &[u8] = b" .,:;i1tfLCG08@";

#[derive(Parser)]
#[command(name = "asciiview", about = "View images in your terminal as ASCII")]
struct Cli {
    //image file path
    path: String,
    //Width of the ASCII output
    #[arg(short, long, default_value_t = 80)]
    width: u32,
}

fn pixel_to_ascii(brightness: u8) -> char {
    let index = (brightness as usize * (ASCII_CHARS.len() - 1))/255;
    ASCII_CHARS[index] as char
}

fn main() {
    let args = Cli::parse();
    
    let img = image::open(&args.path).expect("Couldn not open image");

    let aspectt_ratio = img.height() as f32 / img.width() as f32;
    //0.45 is for chars being taller than widee
    let height = (args.width as f32 * aspectt_ratio * 0.45) as u32;

    //some color
    let img_resized = img.resize_exact(args.width, height, FilterType::Nearest);
    let rgb = img_resized.to_rgb8();
    let gray = img_resized.to_luma8();    

    for y in 0..height {
        for x in 0..args.width {
            let brightness = gray.get_pixel(x, y)[0];
            let ch = pixel_to_ascii(brightness);
            let [r , g ,b] = rgb.get_pixel(x, y).0;
            print!("{}", ch.to_string().truecolor(r, g, b));
        }
        println!();
    }
 
    println!("File: {}", args.path);
    println!("Width: {}", args.width);
}
