use super::widgets::{row, section};
use crate::{
    app::App,
    i18n::t,
    synthesis::inference::compute::{Activity, AdapterId, Backend},
};
use eframe::egui::{CollapsingHeader, ComboBox, Label, Ui};

const BACKENDS: &[(Backend, &str)] = &[
    #[cfg(not(target_arch = "wasm32"))]
    (Backend::Auto, "自动选择（Auto）"),
    (Backend::WebGpu, "GPU（WebGPU）"),
    (Backend::Cpu, "CPU"),
];

pub(super) fn settings(app: &mut App, ui: &mut Ui) {
    section(ui, t("模型推理"));
    let current = app.synthesis.library.settings.compute_backend;
    let mut selected = current;
    row(ui, t("推理计算设备"), |ui| {
        let label = BACKENDS
            .iter()
            .find(|(backend, _)| *backend == current)
            .unwrap()
            .1;
        ComboBox::from_id_salt("inference-device")
            .width(ui.available_width())
            .selected_text(t(label))
            .show_ui(ui, |ui| {
                for &(value, label) in BACKENDS {
                    ui.selectable_value(&mut selected, value, t(label));
                }
            });
    });
    let adapter = adapter_picker(app, ui, selected);
    if selected != current || adapter != app.synthesis.library.settings.compute_adapter {
        app.synthesis.set_compute_settings(selected, adapter);
    }

    let Some(diagnostics) = app.synthesis.compute_diagnostics() else {
        ui.weak(t("正在初始化推理设备…"));
        return;
    };
    let status = &diagnostics.status;
    let execution = match diagnostics.actual {
        "cpu" => "CPU",
        "webgpu" => "WebGPU",
        "mixed" => "WebGPU + CPU",
        _ if diagnostics.activity.gpu_submissions > 0 => t("尚无成功的 GPU 回读"),
        _ => t("尚未执行推理"),
    };
    row(ui, t("实际执行"), |ui| {
        ui.label(execution);
    });
    activity_details(ui, &diagnostics.activity);
    if let Some(device) = &status.device {
        row(ui, t("当前显卡"), |ui| {
            let name = device.id.to_string();
            ui.add(Label::new(&name).truncate()).on_hover_text(name);
        });
    }
    let initialization = match (status.requested, &status.device, &status.error) {
        (_, Some(_), None) => t("已就绪 · 支持计算"),
        (Backend::Cpu, _, _) => t("CPU 已就绪"),
        (Backend::Auto, _, Some(_)) => t("GPU 不可用 · 使用 CPU"),
        _ => t("WebGPU 计算失败"),
    };
    row(ui, t("推理设备状态"), |ui| {
        ui.label(initialization);
    });
    if let Some(error) = &status.error {
        ui.weak(error);
    }
}

fn activity_details(ui: &mut Ui, activity: &Activity) {
    let cpu_calls: u64 = activity
        .cpu_operators
        .values()
        .flat_map(|reasons| reasons.values())
        .sum();
    if activity.gpu_submissions == 0 && cpu_calls == 0 {
        return;
    }
    CollapsingHeader::new(crate::lformat!(
        "本次设备会话 · GPU 已完成 {} 次，共提交 {} 次 · CPU 算子 {} 次",
        activity.completed_gpu_submissions,
        activity.gpu_submissions,
        cpu_calls
    ))
    .id_salt("inference-activity")
    .show(ui, |ui| {
        for (kernel, count) in &activity.gpu_dispatches {
            ui.label(format!("{} · {kernel} × {count}", t("GPU 调度")));
        }
        for (operator, reasons) in &activity.cpu_operators {
            for (reason, count) in reasons {
                ui.label(format!("CPU · {operator} × {count} · {}", t(reason)));
            }
        }
    });
}

fn adapter_picker(app: &App, ui: &mut Ui, backend: Backend) -> Option<AdapterId> {
    const DEFAULT: &str = "自动选择（独显优先）";

    let mut selected = app.synthesis.library.settings.compute_adapter.clone();
    let adapters = app.synthesis.compute_adapters();
    row(ui, t("WebGPU 显卡"), |ui| {
        ui.add_enabled_ui(backend != Backend::Cpu && adapters.is_some(), |ui| {
            let label = selected
                .as_ref()
                .map_or_else(|| t(DEFAULT).to_string(), ToString::to_string);
            ComboBox::from_id_salt("inference-adapter")
                .width(ui.available_width())
                .truncate()
                .selected_text(&label)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut selected, None, t(DEFAULT));
                    for info in adapters
                        .unwrap_or_default()
                        .iter()
                        .filter(|info| info.is_selectable())
                    {
                        ui.selectable_value(
                            &mut selected,
                            Some(info.id.clone()),
                            info.id.to_string(),
                        );
                    }
                })
                .response
                .on_hover_text(label);
        });
    });
    selected
}
