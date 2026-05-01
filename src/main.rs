use plotters::prelude::*;
use plotters::style::text_anchor::{HPos, VPos};
use plotters_backend::{
    BackendColor, BackendStyle, BackendTextStyle, DrawingBackend, DrawingErrorKind,
};
use std::error::Error;

#[derive(Copy, Clone)]
enum PixelState {
    Empty,
    HLine,
    VLine,
    Cross,
    Pixel,
    Text(char),
    Circle(bool),
}

impl PixelState {
    fn to_char(self) -> char {
        match self {
            Self::Empty => ' ',
            Self::HLine => '-',
            Self::VLine => '|',
            Self::Cross => '+',
            Self::Pixel => '.',
            Self::Text(c) => c,
            Self::Circle(filled) => {
                if filled {
                    '@'
                } else {
                    'O'
                }
            }
        }
    }

    fn update(&mut self, new_state: PixelState) {
        *self = match (*self, new_state) {
            (Self::HLine, Self::VLine) | (Self::VLine, Self::HLine) => Self::Cross,
            (_, Self::Circle(filled)) => Self::Circle(filled),
            (Self::Circle(filled), _) => Self::Circle(filled),
            (_, Self::Pixel) | (Self::Pixel, _) => Self::Pixel,
            (_, new) => new,
        };
    }
}

pub struct TextDrawingBackend {
    size: (u32, u32),
    data: Vec<PixelState>,
}

impl TextDrawingBackend {
    fn new(cols: u32, rows: u32) -> Self {
        Self {
            size: (cols, rows),
            data: vec![PixelState::Empty; (cols * rows) as usize],
        }
    }
}

impl DrawingBackend for TextDrawingBackend {
    type ErrorType = std::io::Error;

    fn get_size(&self) -> (u32, u32) {
        self.size
    }

    fn ensure_prepared(&mut self) -> Result<(), DrawingErrorKind<std::io::Error>> {
        Ok(())
    }

    fn present(&mut self) -> Result<(), DrawingErrorKind<std::io::Error>> {
        for r in 0..self.size.1 {
            let mut buf = String::new();
            for c in 0..self.size.0 {
                buf.push(self.data[(r * self.size.0 + c) as usize].to_char());
            }
            println!("{}", buf);
        }
        Ok(())
    }

    fn draw_pixel(
        &mut self,
        pos: (i32, i32),
        color: BackendColor,
    ) -> Result<(), DrawingErrorKind<std::io::Error>> {
        if pos.0 >= 0 && pos.0 < self.size.0 as i32 && pos.1 >= 0 && pos.1 < self.size.1 as i32 {
            if color.alpha > 0.3 {
                self.data[(pos.1 * self.size.0 as i32 + pos.0) as usize].update(PixelState::Pixel);
            }
        }
        Ok(())
    }

    fn draw_line<S: BackendStyle>(
        &mut self,
        from: (i32, i32),
        to: (i32, i32),
        style: &S,
    ) -> Result<(), DrawingErrorKind<Self::ErrorType>> {
        if from.0 == to.0 {
            let x = from.0;
            if x < 0 || x >= self.size.0 as i32 {
                return Ok(());
            }
            let y0 = from.1.min(to.1).max(0);
            let y1 = from.1.max(to.1).min(self.size.1 as i32 - 1);
            for y in y0..=y1 {
                self.data[(y * self.size.0 as i32 + x) as usize].update(PixelState::VLine);
            }
            return Ok(());
        }

        if from.1 == to.1 {
            let y = from.1;
            if y < 0 || y >= self.size.1 as i32 {
                return Ok(());
            }
            let x0 = from.0.min(to.0).max(0);
            let x1 = from.0.max(to.0).min(self.size.0 as i32 - 1);
            for x in x0..=x1 {
                self.data[(y * self.size.0 as i32 + x) as usize].update(PixelState::HLine);
            }
            return Ok(());
        }

        plotters_backend::rasterizer::draw_line(self, from, to, style)
    }

    fn estimate_text_size<S: BackendTextStyle>(
        &self,
        text: &str,
        _: &S,
    ) -> Result<(u32, u32), DrawingErrorKind<Self::ErrorType>> {
        Ok((text.len() as u32, 1))
    }

    fn draw_text<S: BackendTextStyle>(
        &mut self,
        text: &str,
        style: &S,
        pos: (i32, i32),
    ) -> Result<(), DrawingErrorKind<Self::ErrorType>> {
        let (width, height) = self.estimate_text_size(text, style)?;
        let (width, height) = (width as i32, height as i32);

        let dx = match style.anchor().h_pos {
            HPos::Left => 0,
            HPos::Right => -width,
            HPos::Center => -width / 2,
        };

        let dy = match style.anchor().v_pos {
            VPos::Top => 0,
            VPos::Center => -height / 2,
            VPos::Bottom => -height,
        };

        let x_start = pos.0 + dx;
        let y_start = pos.1 + dy;

        if y_start >= 0 && y_start < self.size.1 as i32 {
            for (i, chr) in text.chars().enumerate() {
                let x = x_start + i as i32;
                if x >= 0 && x < self.size.0 as i32 {
                    self.data[(y_start * self.size.0 as i32 + x) as usize]
                        .update(PixelState::Text(chr));
                }
            }
        }
        Ok(())
    }
}

// Метод 1: Рисование графика функции (тонкая линия)
fn draw_function<F, DB>(
    backend: DB,
    title: &str,
    func: F,
    x_range: std::ops::Range<f64>,
    y_range: std::ops::Range<f64>,
    num_points: usize,
) -> Result<(), Box<dyn Error>>
where
    DB: DrawingBackend,
    DB::ErrorType: 'static,
    F: Fn(f64) -> f64,
{
    let root = backend.into_drawing_area();

    // Генерируем точки функции
    let step = (x_range.end - x_range.start) / (num_points - 1) as f64;
    let data: Vec<(f64, f64)> = (0..num_points)
        .map(|i| {
            let x = x_range.start + step * i as f64;
            (x, func(x))
        })
        .collect();

    let mut chart = ChartBuilder::on(&root)
        .margin(1)
        .caption(title, ("sans-serif", (10).percent_height()))
        .set_label_area_size(LabelAreaPosition::Left, (5i32).percent_width())
        .set_label_area_size(LabelAreaPosition::Bottom, (10i32).percent_height())
        .build_cartesian_2d(x_range, y_range)?;

    chart
        .configure_mesh()
        .disable_x_mesh()
        .disable_y_mesh()
        .draw()?;

    // Рисуем линию графика
    chart.draw_series(LineSeries::new(data, &RED))?;

    root.present()?;
    Ok(())
}

// Метод 2: Рисование заданных точек (просто точки)
fn draw_points<DB, I>(
    backend: DB,
    title: &str,
    points: I,
    x_range: std::ops::Range<f64>,
    y_range: std::ops::Range<f64>,
) -> Result<(), Box<dyn Error>>
where
    DB: DrawingBackend,
    DB::ErrorType: 'static,
    I: IntoIterator<Item = (f64, f64)>,
{
    let root = backend.into_drawing_area();

    let mut chart = ChartBuilder::on(&root)
        .margin(1)
        .caption(title, ("sans-serif", (10).percent_height()))
        .set_label_area_size(LabelAreaPosition::Left, (5i32).percent_width())
        .set_label_area_size(LabelAreaPosition::Bottom, (10i32).percent_height())
        .build_cartesian_2d(x_range, y_range)?;

    chart
        .configure_mesh()
        .disable_x_mesh()
        .disable_y_mesh()
        .draw()?;

    // Рисуем просто точки (через Pixel)
    let points_vec: Vec<(f64, f64)> = points.into_iter().collect();
    chart.draw_series(points_vec.iter().map(|&(x, y)| Pixel::new((x, y), &RED)))?;

    root.present()?;
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    // Пример использования метода 1 (функция) - линия
    println!("=== Метод 1: График функции sin(x) ===");
    draw_function(
        TextDrawingBackend::new(100, 30),
        "Sine Wave",
        |x| x.sin(),
        -3.14..3.14,
        -1.2..1.2,
        200,
    )?;

    println!("\n=== Метод 2: Только точки (один символ) ===");
    let points = vec![
        (0.0, 0.0),
        (1.0, 2.0),
        (2.0, 1.0),
        (3.0, 4.0),
        (4.0, 3.0),
        (5.0, 5.0),
    ];

    draw_points(
        TextDrawingBackend::new(100, 30),
        "Points",
        points,
        0.0..5.0,
        0.0..6.0,
    )?;

    Ok(())
}

