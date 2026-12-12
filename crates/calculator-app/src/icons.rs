//! Original Lucide SVG geometry, rendered identically on desktop and WASM.
use eframe::egui::{self, Color32, Vec2};
pub enum Icon {
    Back,
    Download,
    Redo,
    Expand,
    Collapse,
    Cycle,
    Sign,
    Percent,
    Square,
    Checked,
    Info,
    Undo,
    Delete,
}
pub fn paint(ui: &egui::Ui, center: egui::Pos2, size: f32, icon: Icon, color: Color32) {
    let (uri, svg) = match icon {
        Icon::Back => (
            "bytes://lucide-arrow-left.svg",
            include_str!("../../../assets/icons/arrow-left.svg"),
        ),
        Icon::Download => (
            "bytes://lucide-download.svg",
            include_str!("../../../assets/icons/download.svg"),
        ),
        Icon::Redo => (
            "bytes://lucide-redo-2.svg",
            include_str!("../../../assets/icons/redo-2.svg"),
        ),
        Icon::Expand => (
            "bytes://lucide-maximize.svg",
            include_str!("../../../assets/icons/maximize.svg"),
        ),
        Icon::Collapse => (
            "bytes://lucide-minimize.svg",
            include_str!("../../../assets/icons/minimize.svg"),
        ),
        Icon::Cycle => (
            "bytes://lucide-arrow-right-left.svg",
            include_str!("../../../assets/icons/arrow-right-left.svg"),
        ),
        Icon::Sign => (
            "bytes://lucide-diff.svg",
            include_str!("../../../assets/icons/diff.svg"),
        ),
        Icon::Percent => (
            "bytes://lucide-percent.svg",
            include_str!("../../../assets/icons/percent.svg"),
        ),
        Icon::Square => (
            "bytes://lucide-square.svg",
            include_str!("../../../assets/icons/square.svg"),
        ),
        Icon::Checked => (
            "bytes://lucide-square-check.svg",
            include_str!("../../../assets/icons/square-check.svg"),
        ),
        Icon::Info => (
            "bytes://lucide-info.svg",
            include_str!("../../../assets/icons/info.svg"),
        ),
        Icon::Undo => (
            "bytes://lucide-undo-2.svg",
            include_str!("../../../assets/icons/undo-2.svg"),
        ),
        Icon::Delete => (
            "bytes://lucide-delete.svg",
            include_str!("../../../assets/icons/delete.svg"),
        ),
    };
    // A white base allows egui tinting while preserving the original SVG paths.
    let bytes = svg.replace("currentColor", "#ffffff").into_bytes();
    egui::Image::from_bytes(uri, bytes)
        .tint(color)
        .paint_at(ui, egui::Rect::from_center_size(center, Vec2::splat(size)));
}
