use leptos::prelude::*;

#[component]
pub fn DoctorNamePage() -> impl IntoView {
    view! {
        <div class="space-y-8">
            <div>
                <h1 class="text-2xl font-bold text-slate-900">"รายชื่อแพทย์"</h1>
                <p class="text-sm text-slate-600 mt-1">
                    "รายชื่อแพทย์และข้อมูลการออกตรวจของโรงพยาบาลตากสิน"
                </p>
            </div>

            <div class="space-y-4">
                <p class="text-sm text-slate-700 leading-relaxed">
                    "รายชื่อแพทย์ของโรงพยาบาลตากสินประกอบด้วยแพทย์ผู้เชี่ยวชาญในสาขาต่าง ๆ ที่มีประสบการณ์และความเชี่ยวชาญในการให้บริการทางการแพทย์ เพื่อให้ผู้ป่วยได้รับการดูแลและรักษาที่มีคุณภาพสูง"
                </p>
                <p class="text-sm text-slate-700 leading-relaxed">
                    "ข้อมูลการออกตรวจของแพทย์จะช่วยให้ผู้ป่วยสามารถวางแผนการเข้ารับบริการทางการแพทย์ได้อย่างสะดวกและมีประสิทธิภาพ"
                </p>
            </div>
        </div>
    }
}
