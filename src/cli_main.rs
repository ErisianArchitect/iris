use iris::color::{Rgb, ansi};


struct Spaces(usize);

impl std::fmt::Display for Spaces {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        const SPACES: &'static str = "                ";
        let mut remaining = self.0;
        while remaining >= SPACES.len() {
            write!(f, "{}", SPACES)?;
            remaining -= SPACES.len();
        }
        write!(f, "{}", &SPACES[..remaining])?;
        Ok(())
    }
}

struct ColorTableRow<'a, const COLS: usize> {
    row: [&'a str; COLS],
    color: Rgb,
}

struct TableBuilder<'a, const COLS: usize> {
    rows: Vec<ColorTableRow<'a, COLS>>,
    max_lens: [usize; COLS],
}

impl<'a, const COLS: usize> TableBuilder<'a, COLS> {
    pub fn new() -> Self {
        Self {
            rows: Vec::new(),
            max_lens: [0; COLS],
        }
    }
    
    pub fn push(&mut self, color: Rgb, row: [&'a str; COLS]) {
        row.iter()
            .copied()
            .zip(self.max_lens.iter_mut())
            .for_each(|(s, len)| { *len = (*len).max(s.len()); });
        self.rows.push(ColorTableRow {
            color,
            row,
        });
    }

    pub fn write(&self, separator: &str) {
        let lens = &self.max_lens;
        self.rows.iter().enumerate().for_each(move |(i, row)| {
            let is_even = i & 1 == 0;
            print!("{}", separator.trim_start());
            if is_even {
                print!("{}", ansi::AnsiBgRgb(Rgb::gray(0), false));
            }
            print!("{:>03} ", i);
            print!("{} ", row.color.fg(false, "██"));
            row.row.iter()
                .copied()
                .zip(lens.iter().copied())
                .enumerate()
                .for_each(|(i, (col, len))| {
                    let padding = len - col.len();
                    print!("{col}");
                    print!("{}", Spaces(padding));
                    if i + 1 != COLS {
                        print!("{separator}");
                    }
                });
            let hsl = row.color.to_hsl();
            print!("  (h: {:>6.02}, s: {:>4.02}, l: {:>4.02})", hsl.hue, hsl.saturation, hsl.luminance);
            print!("{}", ansi::ansi::RESET_BG);
            println!("{}", separator.trim_end());
        });
    }
}

const fn const_unwrap_opt<T: Copy>(opt: Option<T>) -> T {
    let Some(value) = opt else {
        panic!("None.");
    };
    value
}

fn main() {
    use iris::color::Rgb;
    let mut line = String::with_capacity(256);
    loop {
        std::io::stdin().read_line(&mut line).unwrap();
        if let Some(color) = Rgb::from_str(line.as_str().trim()) {
            let name = 'name: {
                for row in Rgb::HTML_COLOR_TABLE.iter() {
                    if row.value == color {
                        break 'name row.readable_name.as_str();
                    }
                }
                ""
            };
            if name.is_empty() {
                println!("{}: {color} | #{}", color.bg(false, "  "), color.to_hex().as_str());
            } else {
                println!("{}: {color} | #{} | {}", color.bg(false, "  "), color.to_hex().as_str(), name);
            }
        } else {
            println!("<failure>");
        }
        line.clear();
    }
    // let mut table = TableBuilder::new();
    // for row in iris::color::Rgb::HTML_COLOR_TABLE.iter() {
    //     table.push(row.value, [
    //         row.readable_name.as_str(),
    //         row.pascal_name.as_str(),
    //         row.lower_html_name.as_str(),
    //         row.hex_upper.as_str(),
    //     ]);
    // }
    // table.write(" ");
}
