//! Charts with made-up numbers.
use super::group;
use crate::ui::{
    chart::{self, LineChart, Look, Series},
    theme::{self, colors},
    widgets,
};
use eframe::egui::{RichText, Ui};

pub(super) fn show(ui: &mut Ui) {
    let days: Vec<_> = (1..=30).map(|day| format!("{day} Jun")).collect();
    let wave = |scale: f32, phase: f32| -> Vec<f32> {
        let day = |day: u8| f32::from(day) / 30.0;
        let value = |day: f32| (day * 9.0 + phase).sin() * 0.25 + day * 0.7 + 0.4;
        (0..30).map(|index| value(day(index)) * scale).collect()
    };
    let palette = colors().series;
    let series = [
        Series {
            name: "This month",
            color: palette[0],
            look: Look::Area,
            values: wave(100.0, 0.0),
        },
        Series {
            name: "Last month",
            color: palette[1],
            look: Look::Line,
            values: wave(72.0, 1.6),
        },
        Series {
            name: "Limit",
            color: palette[2],
            look: Look::Dashed,
            values: vec![115.0; 30],
        },
    ];
    group(ui, "Over time", |ui| {
        widgets::row(ui, 24.0, |ui| chart::legend(ui, &series));
        ui.add_space(6.0);
        let chart = LineChart {
            name: "Requests",
            height: 220.0,
            names: &days,
            series: &series,
            unit: "requests",
        };
        chart.show(ui);
    });
    group(ui, "Compared", |ui| {
        let values = [
            ("Mon", 42.0),
            ("Tue", 58.0),
            ("Wed", 51.0),
            ("Thu", 67.0),
            ("Fri", 73.0),
            ("Sat", 24.0),
            ("Sun", 18.0),
        ];
        chart::bars(ui, "Requests by weekday", 180.0, &values);
    });
    group(ui, "Key numbers", |ui| {
        super::samples(ui, |ui| {
            for (name, value, change) in [
                ("Requests", "12,480", "+8%"),
                ("Failed", "0.4%", "−0.2%"),
                ("Median", "38 ms", "−3 ms"),
            ] {
                eframe::egui::Frame::new()
                    .fill(colors().raise)
                    .corner_radius(theme::CONTROL_RADIUS)
                    .inner_margin(14)
                    .show(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.set_width(120.0);
                            ui.label(RichText::new(name).small().color(colors().muted));
                            ui.add_space(3.0);
                            ui.label(RichText::new(value).font(theme::semibold(20.0)));
                            ui.add_space(3.0);
                            ui.label(RichText::new(change).small().color(colors().success));
                        });
                    });
            }
        });
    });
}
