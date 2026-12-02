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

fn calc(line: &str) -> usize {
	let mut pos = Colour::Red;
	let mut distance: usize = 0;

	for byte in line.as_bytes() {
		let new_pos = Colour::from_byte(*byte).unwrap();
		distance += pos.distance_to(new_pos);
		pos = new_pos;
	}
	distance
}

fn rearrange(line: &str) -> String {
	let mut count: [usize; Colour::COUNT] = [0; Colour::COUNT];
	for byte in line.as_bytes() {
		let col = Colour::from_byte(*byte).unwrap();
		count[col as usize] += 1;
	}

	let mut result = String::new();
	result.push_str("r".repeat(count[Colour::Red as usize]).as_str());
	result.push_str("v".repeat(count[Colour::Violet as usize]).as_str());
	result.push_str("b".repeat(count[Colour::Blue as usize]).as_str());
	result.push_str("g".repeat(count[Colour::Green as usize]).as_str());
	result.push_str("y".repeat(count[Colour::Yellow as usize]).as_str());
	result.push_str("o".repeat(count[Colour::Orange as usize]).as_str());
	result
}

fn main() {
	let reader = std::io::BufReader::new(std::io::stdin());
	for line in reader.lines() {
		let line = line.unwrap();
		let line = line.trim();
		if !line.is_empty() {
			println!("Part1: {}", calc(line));
			println!("Part2: {}", calc(rearrange(line).as_str()));
		}
	}
}
