fn draw_console_pie_chart(inside_count: usize, total: usize) {
    let width = 50; // Немного увеличим для наглядности
    let height = 20;
    let radius = 9.0;
    let center_x = 25.0;
    let center_y = 10.0;

    // Считаем процент
    let percent_inside = if total > 0 {
        (inside_count as f64 / total as f64) * 100.0
    } else {
        0.0
    };

    // Угол границы (в радианах)
    let threshold_angle = (percent_inside / 100.0) * 2.0 * std::f64::consts::PI;
    println!("Всего точек: {}", total);
    println!(
        "Внутри области (O): {} ({:.1}%)",
        inside_count, percent_inside
    );
    println!(
        "Снаружи области (.): {} ({:.1}%)",
        total - inside_count,
        100.0 - percent_inside
    );
    println!();

    for y in 0..height {
        for x in 0..width {
            // Коэффициент 2.2 выравнивает пропорции символов в консоли
            let dx = (x as f64 - center_x) / 2.2;
            let dy = y as f64 - center_y;
            let dist = (dx * dx + dy * dy).sqrt();

            if dist < radius {
                // Вычисляем угол точки (atan2 дает от -PI до PI)
                let mut angle = dy.atan2(dx);

                // Сдвигаем на 90 градусов (PI/2), чтобы сектор начинался сверху
                angle -= std::f64::consts::FRAC_PI_2;

                // Приводим к диапазону [0..2PI]
                if angle < 0.0 {
                    angle += 2.0 * std::f64::consts::PI;
                }

                if angle < threshold_angle {
                    print!("O"); // Заполненная часть
                } else {
                    print!("."); // Пустая часть
                }
            } else {
                print!(" ");
            }
        }
        println!();
    }
}

fn print_grid(grid: &Vec<Vec<usize>>, x_coordinates: &Vec<f64>, y_coordinates: &Vec<f64>) {
    let x_len = x_coordinates.len();
    let y_len = y_coordinates.len();

    // Итерируемся по Y сверху вниз (строки таблицы)
    for j in (0..y_len).rev() {
        // Итерируемся по X (столбцы таблицы)
        for i in 0..x_len {
            print!("{:>5} ", grid[i][j]);
        }
        // Выводим соответствующую Y-координату
        println!(" | {:>6.2}", y_coordinates[j]);
    }

    // Вывод разделительной линии
    for _ in 0..x_len {
        print!("{:>5} ", "─");
    }
    println!("─┼───────"); // Красивый уголок

    // Вывод X координат
    for x in x_coordinates {
        print!("{:>5.2} ", x);
    }
    println!();
}

fn dominant_search(
    points: Vec<(f64, f64)>,
    x_l: f64,
    x_r: f64,
    y_b: f64,
    y_t: f64,
) -> Result<usize, Box<dyn std::error::Error>> {
    // 1. Собираем, сортируем и удаляем дубликаты для X
    let mut x_coordinates = points.iter().map(|f| f.0).collect::<Vec<f64>>();
    x_coordinates.sort_by(f64::total_cmp);
    x_coordinates.dedup_by(|a, b| (*a - *b).abs() < f64::EPSILON);

    // 2. Собираем, сортируем и удаляем дубликаты для Y
    let mut y_coordinates = points.iter().map(|f| f.1).collect::<Vec<f64>>();
    y_coordinates.sort_by(f64::total_cmp);
    y_coordinates.dedup_by(|a, b| (*a - *b).abs() < f64::EPSILON);
    // Инициализация префиксной сетки
    let mut grid = vec![vec![0_usize; y_coordinates.len()]; x_coordinates.len()];

    // 3. Заполнение сетки (оптимизировано через бинарный поиск)
    for point in &points {
        let x_idx = x_coordinates
            .binary_search_by(|probe| probe.total_cmp(&point.0))
            .map_err(|_| "Компонента X не найдена в координатах")?;

        let y_idx = y_coordinates
            .binary_search_by(|probe| probe.total_cmp(&point.1))
            .map_err(|_| "Компонента Y не найдена в координатах")?;

        for i in x_idx..x_coordinates.len() {
            for j in y_idx..y_coordinates.len() {
                grid[i][j] += 1;
            }
        }
    }

    print_grid(&grid, &x_coordinates, &y_coordinates);

    // 4. Поиск граничных индексов в сетке с помощью partition_point
    // Находим первый индекс, где координата НЕ меньше/больше заданной границы
    let idx_x_r = x_coordinates
        .partition_point(|&x| x <= x_r)
        .saturating_sub(1);
    let idx_x_l = x_coordinates
        .partition_point(|&x| x < x_l)
        .saturating_sub(1);
    let idx_y_t = y_coordinates
        .partition_point(|&y| y <= y_t)
        .saturating_sub(1);
    let idx_y_b = y_coordinates
        .partition_point(|&y| y < y_b)
        .saturating_sub(1);

    // Вызов вашей функции отладки (закомментировано для примера)
    // print_grid(&grid, &x_coordinates, &y_coordinates);

    // 5. Расчет количества точек внутри прямоугольной области [x_l, x_r] x [y_b, y_t]
    // Используется стандартная формула двумерных префиксных сумм
    let count_inside = grid[idx_x_r][idx_y_t] - grid[idx_x_r][idx_y_b] - grid[idx_x_l][idx_y_t]
        + grid[idx_x_l][idx_y_b];

    println!("Углы прямоугольника:({},{}),({},{})", x_l, y_b, x_r, y_t);

    Ok(count_inside)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dots = vec![
        (5.0, 5.0),
        (5.0, 5.0),
        (5.0, 5.0),
        (2.0, 1.0),
        (2.0, 3.0),
        (2.0, 5.0),
        (2.0, 7.0),
        (2.0, 9.0),
        (8.0, 1.0),
        (8.0, 3.0),
        (8.0, 5.0),
        (8.0, 7.0),
        (8.0, 9.0),
        (1.0, 3.0),
        (3.0, 3.0),
        (5.0, 3.0),
        (7.0, 3.0),
        (9.0, 3.0),
        (1.0, 7.0),
        (3.0, 7.0),
        (5.0, 7.0),
        (7.0, 7.0),
        (9.0, 7.0),
        (4.0, 4.0),
        (6.0, 6.0),
        (10.0, 10.0),
        (1.0, 10.0),
        (10.0, 1.0),
    ];

    // Передаем реальные координаты f64 вместо индексов матрицы
    let inside = dominant_search(dots, 3.0, 6.0, 3.0, 9.0)?;
    println!("Points inside rectangle: {}", inside);

    draw_console_pie_chart(inside, 28); // Передаем результат в чарт (28 — всего точек)
    Ok(())
}
