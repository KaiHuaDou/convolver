use crate::colormode::*;
use fast_math::*;

pub enum Pos {
    Max,
    Mid,
    Min,
}

pub struct Neighbors<T>
where
    T: ColorValue,
{
    pub size: usize,
    pub data: Vec<[T; 4]>,
}

impl<T> Neighbors<T>
where
    T: ColorValue,
{
    #[inline]
    pub fn none(&self) -> [T; 4] {
        self.data[self.size * self.size / 2]
    }

    #[inline]
    pub fn blur(&self) -> [T; 4] {
        let (sum_r, sum_g, sum_b, sum_a) =
            self.data.iter().fold((0f32, 0f32, 0f32, 0f32), |(r, g, b, a), pixel| {
                (r + pixel[0].into(), g + pixel[1].into(), b + pixel[2].into(), a + pixel[3].into())
            });
        let area = self.data.len() as f32;
        [
            T::from((sum_r + area / 2.0) / area),
            T::from((sum_g + area / 2.0) / area),
            T::from((sum_b + area / 2.0) / area),
            T::from((sum_a + area / 2.0) / area),
        ]
    }

    #[inline]
    pub fn positional(&self, location: Pos) -> [T; 4] {
        let mut result: [T; 4] = [T::from(0u8); 4];
        result.iter_mut().enumerate().for_each(|(i, value)| {
            let mut channels: Vec<T> = self.data.iter().map(|pixel| pixel[i]).collect();
            channels.sort_unstable_by(|a, b| a.partial_cmp(b).unwrap());

            let len = self.data.len();
            *value = match location {
                Pos::Min => channels[0],
                Pos::Max => channels[len - 1],
                Pos::Mid => channels[len / 2],
            };
        });
        result
    }

    #[inline]
    pub fn leave(&self, channel: usize) -> [T; 4] {
        let mut result = [T::from(0u8), T::from(0u8), T::from(0u8), T::from(255u8)];
        result[channel] = self.data[self.size * self.size / 2][channel];
        result
    }

    #[inline]
    pub fn kernel(&self, kernel: &Vec<f32>) -> [T; 4] {
        let (mut sum_0, mut sum_1, mut sum_2) = (0.0f32, 0.0f32, 0.0f32);
        for (&k, data) in kernel.iter().zip(self.data.iter()) {
            sum_0 += data[0].into() * k;
            sum_1 += data[1].into() * k;
            sum_2 += data[2].into() * k;
        }
        [T::from(sum_0).dclamp(0), T::from(sum_1).dclamp(1), T::from(sum_2).dclamp(2), T::from(255u8)]
    }

    #[inline]
    pub fn bilateral_filter(&self, kernel_sigma: &Vec<f32>) -> [T; 4] {
        let center = self.size / 2;
        let center_idx = center * self.size + center;
        let center_pixel = self.data[center_idx];
        let center_pixel_f32: [f32; 4] = [
            center_pixel[0].into(),
            center_pixel[1].into(),
            center_pixel[2].into(),
            center_pixel[3].into(),
        ];

        let area = self.size * self.size;
        let sigma_factor = 2.0 * kernel_sigma[area] * kernel_sigma[area];
        let color_factor = -1.0 / (2.0 * sigma_factor);

        let mut result = [0.0f32; 4];
        let mut total_weight = 0.0;

        for (pixel, &space_weight) in self.data.iter().zip(kernel_sigma) {
            let p0: f32 = pixel[0].into();
            let p1: f32 = pixel[1].into();
            let p2: f32 = pixel[2].into();
            let p3: f32 = pixel[3].into();

            let diff0 = p0 - center_pixel_f32[0];
            let diff1 = p1 - center_pixel_f32[1];
            let diff2 = p2 - center_pixel_f32[2];
            let diff3 = p3 - center_pixel_f32[3];

            let range_weight = (exp_raw(diff0 * diff0 * color_factor)
                + exp_raw(diff1 * diff1 * color_factor)
                + exp_raw(diff2 * diff2 * color_factor)
                + exp_raw(diff3 * diff3 * color_factor))
                / 4.0;

            let weight = space_weight * range_weight;
            total_weight += weight;

            result[0] += p0 * weight;
            result[1] += p1 * weight;
            result[2] += p2 * weight;
            result[3] += p3 * weight;
        }

        result[0] /= total_weight;
        result[1] /= total_weight;
        result[2] /= total_weight;
        result[3] /= total_weight;

        [T::from(result[0]), T::from(result[1]), T::from(result[2]), T::from(result[3])]
    }
}
