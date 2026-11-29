fn main() {
    let chars = b" .:-+*#%@";
    let path = "images/_01.ppm";
    let content = std::fs::read_to_string(path).unwrap();
    let mut parts = content.split_whitespace();

    let _format = parts.next().unwrap();
    let width: usize = parts.next().unwrap().parse().unwrap();
    let height: usize = parts.next().unwrap().parse().unwrap();
    let max_color: f32 = parts.next().unwrap().parse().unwrap();

    let mut pixels: Vec<f32> = Vec::with_capacity(width * height);

    for _ in 0..width * height {
        let r: f32 = parts.next().unwrap().parse().unwrap();
        let g: f32 = parts.next().unwrap().parse().unwrap();
        let b: f32 = parts.next().unwrap().parse().unwrap();
        let brightness = 0.299 * r
                       + 0.587 * g
                       + 0.114 * b;
        pixels.push(brightness);
    }

    let cols = 1500;
    let x = width.div_ceil(cols).max(1);
    let y = x * 3;

    let mut result = String::new();

    for row in (0..height).step_by(y) {
        for col in (0..width).step_by(x) {
            let brightness = pixels[width * row + col];
            let a = brightness / max_color;
            let b = a * (chars.len() - 1) as f32;
            let i = b.round() as usize;
            result.push(chars[i] as char);
        }
        result.push('\n');
    }
    println!("{result}");
}
