use std::{error::Error, time::{ Duration, Instant }};
use grid_kit::Grid;




pub struct PerformanceRapport<T> {
	methods:Vec<(String, u32, Box<dyn Fn(T)>)>,
	rapport_images:Vec<Grid<u32>>
}
impl<T:Clone> PerformanceRapport<T> {

	/// Create a new performance reporter. Does not have any methods or results yet.
	pub fn new() -> PerformanceRapport<T> {
		PerformanceRapport { methods: Vec::new(), rapport_images: Vec::new() }
	}

	/// Return self with an additional method.
	pub fn with_method<U:Fn(T) + 'static, W:ToString>(mut self, method_title:W, aarrggbb_color:u32, method:U) -> Self {
		self.methods.push((method_title.to_string(), aarrggbb_color, Box::new(method)));
		self
	}



	/* RAPPORT IMAGES METHODS */

	/// Return self with a bar-graph result where the titles of the datasets are spread on the X-axis and the duration of the methods determine the height of the bars. Automatically runs tests, so make sure to add all methods relevant before calling this method.
	pub fn with_bar_graph<U:ToString>(mut self, _graph_title:&str, titled_datasets:Vec<(U, T)>) -> Self {
		const IMAGE_HEIGHT:usize = 400;
		const IMAGE_HEIGHT_U128:u128 = IMAGE_HEIGHT as u128;
		const BAR_WIDTH:usize = 60;
		const GROUP_PADDING:usize = 20;

		// Measure performance for all methods with all datasets.
		let mut measured_results:Vec<(String, Vec<(String, u32, Duration)>)> = Vec::new();
		for (dataset_title, dataset_data) in titled_datasets {
			let dataset_results:Vec<(String, u32, Duration)> = self.methods.iter().map(|(method_title, method_color, method)| (method_title.to_string(), *method_color, Self::measure_method_duration(method, dataset_data.clone()))).collect();
			measured_results.push((dataset_title.to_string(), dataset_results));
		}
		let max_duration:Duration = measured_results.iter().map(|(_title, measurements)| measurements.iter().map(|(_, _, duration)| duration)).flatten().max().cloned().unwrap_or_default();
		let max_duration_nanos:u128 = max_duration.as_nanos();
		
		// Create full image.
		let image_width:usize = (measured_results.len() - 1) * GROUP_PADDING + measured_results.iter().map(|(_, measurements)| measurements.len()).sum::<usize>() * BAR_WIDTH;
		let mut image:Grid<u32> = Grid::new(vec![0xFF000000; image_width * IMAGE_HEIGHT], image_width, IMAGE_HEIGHT);
		let mut x:usize = 0;
		for (_dataset_title, dataset_measurements) in measured_results {
			for (_method_title, color, duration) in dataset_measurements {
				let bar_height:usize = (IMAGE_HEIGHT_U128 * duration.as_nanos() as u128 / max_duration_nanos) as usize;
				let bar:Grid<u32> = Grid::new(vec![color; BAR_WIDTH * bar_height], BAR_WIDTH, bar_height);
				image.append_at(&bar, (x, IMAGE_HEIGHT - bar_height));
				x += BAR_WIDTH;
			}
			x += GROUP_PADDING;
		}
		self.rapport_images.push(image);

		// Return self.
		self
	}

	/// Write image to designated path.
	pub fn write_to(&self, file_path:&str) -> Result<(), Box<dyn Error>> {
		const IMAGE_MARIN:usize = 20;
		
		// Combine images.
		let full_image_content_width:usize = self.rapport_images.iter().map(|image| image.width()).max().unwrap_or_default();
		let full_image_width:usize = full_image_content_width + 2 * IMAGE_MARIN;
		let full_image_height:usize = self.rapport_images.iter().map(|image| image.height()).sum::<usize>() + self.rapport_images.len() * IMAGE_MARIN + IMAGE_MARIN;
		let mut full_image:Grid<u32> = Grid::new(vec![0; full_image_width * full_image_height], full_image_width, full_image_height);
		let mut y:usize = IMAGE_MARIN;
		for image in &self.rapport_images {
			let x:usize = IMAGE_MARIN + (full_image_content_width - image.width()) / 2;
			full_image.append_at(image, (x, y));
			y += image.height() + IMAGE_MARIN;
		}
		full_image.to_png(file_path)?;

		// Return success.
		Ok(())
	}



	/* HELPER METHODS */

	/// Execute a function with the given dataset and return the duration it took to finish the method.
	fn measure_method_duration(method:&Box<dyn Fn(T)>, data:T) -> Duration {
		let start:Instant = Instant::now();
		method(data);
		start.elapsed()
	}
}



#[cfg(test)]
#[test]
fn test() {
	use std::thread::sleep;

	PerformanceRapport::new()
		.with_method("sleep_default", 0xFFFF0000, |input:u64| { sleep(Duration::from_millis(input)); })
		.with_method("sleep_double", 0xFF00FF00, |input:u64| { sleep(Duration::from_millis(input * 2)); })
		.with_bar_graph("sleep_at_interval", (0..8).map(|index| (index, index as u64)).collect::<Vec<(usize, u64)>>())
		.write_to("test.png").expect("Could not write PNG");
}