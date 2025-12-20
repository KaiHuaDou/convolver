use crate::colormode::*;
use crate::matrix::*;
use palette::IntoColor;
use png;
use std::any::TypeId;
use std::fs;
use std::io::{self, BufReader};

impl<T> Matrix<T>
where
    T: ColorValue + 'static,
{
    pub fn read_png(filename: &str) -> io::Result<Self> {
        if TypeId::of::<T>() == TypeId::of::<Rgb>() {
            let m = Matrix::<Rgb>::_read_png(filename)?;
            let ptr = Box::into_raw(Box::new(m)) as *mut Matrix<T>;
            Ok(unsafe { *Box::from_raw(ptr) })
        } else if TypeId::of::<T>() == TypeId::of::<Hsl>() {
            let m = Matrix::<Hsl>::_read_png(filename)?;
            let ptr = Box::into_raw(Box::new(m)) as *mut Matrix<T>;
            Ok(unsafe { *Box::from_raw(ptr) })
        } else if TypeId::of::<T>() == TypeId::of::<Luv>() {
            let m = Matrix::<Luv>::_read_png(filename)?;
            let ptr = Box::into_raw(Box::new(m)) as *mut Matrix<T>;
            Ok(unsafe { *Box::from_raw(ptr) })
        } else {
            unreachable!()
        }
    }

    pub fn write_png(&self, filename: &str) -> std::io::Result<()> {
        if TypeId::of::<T>() == TypeId::of::<Rgb>() {
            let ptr = self as *const Matrix<T> as *const Matrix<Rgb>;
            let m = unsafe { &*ptr };
            m._write_png(filename)
        } else if TypeId::of::<T>() == TypeId::of::<Hsl>() {
            let ptr = self as *const Matrix<T> as *const Matrix<Hsl>;
            let m = unsafe { &*ptr };
            m._write_png(filename)
        } else if TypeId::of::<T>() == TypeId::of::<Luv>() {
            let ptr = self as *const Matrix<T> as *const Matrix<Luv>;
            let m = unsafe { &*ptr };
            m._write_png(filename)
        } else {
            unreachable!()
        }
    }
}

impl Matrix<Rgb> {
    pub fn _read_png(filename: &str) -> io::Result<Self> {
        let file = fs::File::open(filename)?;
        let mut reader = png::Decoder::new(BufReader::new(file)).read_info()?;

        let info = reader.info();
        if info.color_type != png::ColorType::Rgb || info.bit_depth != png::BitDepth::Eight {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!(
                    "Unsupported PNG format: expected RGB8, got {:?} with {:?} depth",
                    info.color_type, info.bit_depth
                ),
            ));
        }

        let width = info.width as usize;
        let height = info.height as usize;
        let buffer_size = width * height * 3;

        let mut buffer = vec![0; buffer_size];
        reader.next_frame(&mut buffer)?;

        let data: Vec<_> = buffer
            .chunks_exact(3)
            .map(|chunk| [Rgb(chunk[0]), Rgb(chunk[1]), Rgb(chunk[2])])
            .collect();

        Ok(Matrix { rows: height, cols: width, data })
    }

    pub fn _write_png(&self, filename: &str) -> io::Result<()> {
        let file = fs::File::create(filename)?;
        let ref mut buffer = io::BufWriter::new(file);
        let mut encoder = png::Encoder::new(buffer, self.cols as u32, self.rows as u32);
        encoder.set_color(png::ColorType::Rgb);
        let mut writer = encoder.write_header()?;
        let result: &[u8] = unsafe {
            std::slice::from_raw_parts(self.data.as_ptr() as *const u8, self.data.len() * 3)
        };
        writer.write_image_data(result)?;
        Ok(())
    }
}

impl Matrix<Hsl> {
    pub fn _read_png(filename: &str) -> io::Result<Self> {
        let matrixu8 = Matrix::<Rgb>::_read_png(filename)?;
        let dataf32 = matrixu8
            .data
            .iter()
            .map(|x| {
                let color: palette::Hsl = palette::Srgb::new(
                    x[0].0 as f32 / 255.0,
                    x[1].0 as f32 / 255.0,
                    x[2].0 as f32 / 255.0,
                )
                .into_color();
                [Hsl(color.hue.into_degrees()), Hsl(color.saturation), Hsl(color.lightness)]
            })
            .collect();
        Ok(Matrix { rows: matrixu8.rows, cols: matrixu8.cols, data: dataf32 })
    }

    pub fn _write_png(&self, filename: &str) -> io::Result<()> {
        let datau8 = self
            .data
            .iter()
            .map(|x| {
                let color: palette::Srgb = palette::Hsl::new(x[0].0, x[1].0, x[2].0).into_color();
                [
                    Rgb((color.red * 255.0) as u8),
                    Rgb((color.green * 255.0) as u8),
                    Rgb((color.blue * 255.0) as u8),
                ]
            })
            .collect();
        let matrix_rgb = Matrix::<Rgb> { rows: self.rows, cols: self.cols, data: datau8 };
        matrix_rgb._write_png(filename)?;
        Ok(())
    }
}

impl Matrix<Luv> {
    pub fn _read_png(filename: &str) -> io::Result<Self> {
        let matrix_rgb = Matrix::<Rgb>::_read_png(filename)?;
        let dataf32 = matrix_rgb
            .data
            .iter()
            .map(|x| {
                let color: palette::Luv = palette::Srgb::new(
                    x[0].0 as f32 / 255.0,
                    x[1].0 as f32 / 255.0,
                    x[2].0 as f32 / 255.0,
                )
                .into_color();
                [Luv(color.l), Luv(color.u), Luv(color.v)]
            })
            .collect();
        Ok(Matrix { rows: matrix_rgb.rows, cols: matrix_rgb.cols, data: dataf32 })
    }

    pub fn _write_png(&self, filename: &str) -> io::Result<()> {
        let datau8 = self
            .data
            .iter()
            .map(|x| {
                let color: palette::Srgb = palette::Luv::new(x[0].0, x[1].0, x[2].0).into_color();
                [
                    Rgb((color.red * 255.0) as u8),
                    Rgb((color.green * 255.0) as u8),
                    Rgb((color.blue * 255.0) as u8),
                ]
            })
            .collect();
        let matrix_rgb = Matrix::<Rgb> { rows: self.rows, cols: self.cols, data: datau8 };
        matrix_rgb._write_png(filename)?;
        Ok(())
    }
}
