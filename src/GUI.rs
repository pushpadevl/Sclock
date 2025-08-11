use egui::{Painter, Pos2, Color32};

// Draw sector of a pie chart
fn draw_sector(painter: &Painter, center: Pos2, radius: f32, start_deg: f32, sweep_deg: f32, color: Color32) {
    let n_points = 30; // number of points to draw arc
    let angles = (0..=n_points).map(|i| {
        let angle = start_deg + (sweep_deg * i as f32 / n_points as f32);
        angle.to_radians()
    });
    
    let mut points = vec![center];
    
    for angle in angles {
        let x = center.x + radius * angle.cos();
        let y = center.y + radius * angle.sin();
        points.push(Pos2::new(x, y));
    }
    
    painter.add(egui::Shape::closed_line(points, color));
    // You can use egui::Shape::convex_polygon for filled sector
}
