use std::cmp::Ordering;
use std::io::BufRead;

#[derive(Clone, Copy)]
enum Colour {
	Red,
	Orange,
	Yellow,
	Green,
	Blue,
	Violet,
}

impl Colour {
	// There is probably some way to get the compiler to tell how many
	// discriminants an enum has, but eh, good enough
	const COUNT: usize = (Colour::Violet as usize) + 1;

	fn distance_to(self, other: Self) -> usize {
		let a = self as usize;
		let b = other as usize;
		match a.cmp(&b) {
			Ordering::Less => {
				b - a
			},
			Ordering::Equal => {
				Self::COUNT
			},
			Ordering::Greater => {
				Self::COUNT + b - a
			}
		}
	}

	fn from_byte(byte: u8) -> Option<Self> {
		unsafe {
			match char::from_u32_unchecked(byte as u32) {
				'r' => Some(Self::Red),
				'o' => Some(Self::Orange),
				'y' => Some(Self::Yellow),
				'g' => Some(Self::Green),
				'b' => Some(Self::Blue),
				'v' => Some(Self::Violet),
				_ => None,
			}
		}
	}
}

fn calc(line: &str) {
	let mut pos = Colour::Red;
	let mut distance: usize = 0;

	for byte in line.as_bytes() {
		let new_pos = Colour::from_byte(*byte).unwrap();
		distance += pos.distance_to(new_pos);
		pos = new_pos;
	}
	println!("Part1: {}", distance);
}

fn main() {
	let reader = std::io::BufReader::new(std::io::stdin());
	for line in reader.lines() {
		let line = line.unwrap();
		let line = line.trim();
		if !line.is_empty() {
			calc(line)
		}
	}
}
