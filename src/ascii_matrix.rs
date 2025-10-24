use super::BrightnessOptions;
use crate::Result;
use image::ImageReader;
use std::convert::AsRef;
use std::fmt::Display;
use std::path::Path;

pub struct AsciiMatrix {
    matrix: Vec<Vec<char>>,
}

impl AsciiMatrix {
    pub fn new<T>(image_path: T, brigh_mapping: BrightnessOptions, inverted: bool) -> Result<Self>
    where
        T: AsRef<Path>,
    {
        let pixel_ascii_map: Vec<char> =
            "`^\",:;Il!i~+_-?][}{1)(|\\/tfjrxnuvczXYUJCLQ0OZmwqpdbkhao*#MW&8%B@$"
                .chars()
                .collect();

        let img = ImageReader::open(image_path)?.decode()?;
        let img = img.resize(640, 480, image::imageops::FilterType::Nearest);

        let rgb_img = img.to_rgb8();

        let (width, height) = rgb_img.dimensions();

        let mut ascii_matrix: Vec<Vec<char>> = vec![vec![' '; width as usize]; height as usize];

        // Calculate the brightness
        // Then convert to ascii
        for (x, y, &pixel) in rgb_img.enumerate_pixels() {
            // Get the brightness of the current pixel
            let avg = match brigh_mapping {
                BrightnessOptions::Average => {
                    ((pixel[0] as u16 + pixel[1] as u16 + pixel[2] as u16) / 3u16) as u8
                }

                BrightnessOptions::Lightness => {
                    let mut max = pixel[0] as u16;
                    let mut min = pixel[0] as u16;

                    for i in 0..3 {
                        if max < pixel[i] as u16 {
                            max = pixel[i] as u16;
                        }

                        if min > pixel[i] as u16 {
                            min = pixel[i] as u16;
                        }
                    }

                    ((max + min) / 2 as u16) as u8
                }

                BrightnessOptions::Luminosty => {
                    let tmp = (0.21 * pixel[0] as f32) as f32
                        + (0.72 * pixel[1] as f32) as f32
                        + (0.07 * pixel[2] as f32);

                    tmp as u8
                }
            };

            let avg = if inverted { 255 - avg } else { avg };

            let index = (avg as f32 / 255.0 * (pixel_ascii_map.len() - 1) as f32).round() as usize;

            ascii_matrix[y as usize][x as usize] = pixel_ascii_map[index];
        }

        let tmp = Self {
            matrix: ascii_matrix,
        };

        Ok(tmp)
    }
}

impl Display for AsciiMatrix {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut dis = String::new();

        for row in &self.matrix {
            for &ch in row {
                dis.push(ch);
            }
            dis.push('\n');
        }

        write!(f, "{dis}")
    }
}
