pub fn write_header(w: usize, h: usize) {
    println!("P3");
    println!("{w} {h}");
    println!("255");
}

pub fn write_rgb(r: u8, g: u8, b: u8) {
    println!("{r} {g} {b}");
}
