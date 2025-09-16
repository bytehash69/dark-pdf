use image::{open, Rgba, RgbaImage};
use std::fs;
use std::path::Path;
use std::process::Command;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();

    if args.len() != 2 {
        println!("Usage: {} <pdf_path>", args[0]);
        println!("Example: {} input.pdf", args[0]);
        return Ok(());
    }

    let pdf_path = &args[1];
    let pdf_file = Path::new(pdf_path);

    if !pdf_file.exists() {
        println!("Error: PDF file '{}' not found", pdf_path);
        return Ok(());
    }

    println!("Converting PDF to images...");

    // Create temporary directory for images
    fs::create_dir_all("temp_images")?;
    fs::create_dir_all("output")?;

    // Convert PDF to images using pdftoppm
    let output = Command::new("pdftoppm")
        .arg("-png")
        .arg("-r")
        .arg("150") // 150 DPI for good quality
        .arg(pdf_path)
        .arg("temp_images/page")
        .output();

    match output {
        Ok(result) => {
            if !result.status.success() {
                println!("pdftoppm failed. Trying ImageMagick convert...");

                // Fallback to ImageMagick
                let convert_result = Command::new("convert")
                    .arg("-density")
                    .arg("150")
                    .arg(pdf_path)
                    .arg("temp_images/page-%03d.png")
                    .output();

                if let Err(_) = convert_result {
                    println!("Both pdftoppm and convert failed.");
                    println!("Please install poppler-utils (pdftoppm) or imagemagick:");
                    println!("  sudo apt install poppler-utils  # or");
                    println!("  sudo pacman -S poppler         # for Arch");
                    return Ok(());
                }
            }
        }
        Err(_) => {
            println!("pdftoppm not found. Trying ImageMagick convert...");

            let convert_result = Command::new("convert")
                .arg("-density")
                .arg("150")
                .arg(pdf_path)
                .arg("temp_images/page-%03d.png")
                .output();

            if let Err(_) = convert_result {
                println!("Neither pdftoppm nor convert found.");
                println!("Please install one of:");
                println!("  sudo apt install poppler-utils");
                println!("  sudo apt install imagemagick");
                return Ok(());
            }
        }
    }

    println!("Processing and inverting images...");

    // Process all generated images
    let temp_dir = Path::new("temp_images");
    let mut processed_images = Vec::new();

    // Collect and sort files to maintain page order
    let mut image_files: Vec<_> = fs::read_dir(temp_dir)?
        .filter_map(|entry| {
            let entry = entry.ok()?;
            let path = entry.path();
            if let Some(extension) = path.extension() {
                if matches!(extension.to_str(), Some("png")) {
                    return Some(path);
                }
            }
            None
        })
        .collect();

    image_files.sort();

    for (index, image_path) in image_files.iter().enumerate() {
        let output_path = process_image(image_path, index + 1)?;
        processed_images.push(output_path);
    }

    if processed_images.is_empty() {
        println!("No images were generated from the PDF.");
    } else {
        println!(
            "Successfully processed {} pages from PDF",
            processed_images.len()
        );
        println!("Individual dark pages saved in 'output/' directory");
    }

    // Clean up temporary files
    fs::remove_dir_all("temp_images")?;

    Ok(())
}

fn process_image(input_path: &Path, page_num: usize) -> Result<String, Box<dyn std::error::Error>> {
    // Load the image
    let img = open(input_path)?;
    let mut rgba_img = img.to_rgba8();

    // Invert colors (preserve alpha)
    for pixel in rgba_img.pixels_mut() {
        let [r, g, b, a] = pixel.0;
        *pixel = Rgba([255 - r, 255 - g, 255 - b, a]);
    }

    // Generate output filename with page number
    let output_path = format!("output/page_{:03}_dark.png", page_num);

    // Save the inverted image
    rgba_img.save(&output_path)?;
    println!("Processed page {}: {}", page_num, output_path);

    Ok(output_path)
}
