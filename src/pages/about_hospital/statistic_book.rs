use leptos::prelude::*;

#[component]
pub fn StatisticBookPage() -> impl IntoView {
    view! {
        <div class="space-y-8">
            <div>
                <h1 class="text-2xl font-bold text-slate-900">"หนังสือสถิติ"</h1>
                <p class="text-sm text-slate-600 mt-1">
                    "ข้อมูลสถิติและรายงานประจำปีของโรงพยาบาลตากสิน"
                </p>
            </div>

            <div class="space-y-4">
                <p class="text-sm text-slate-700 leading-relaxed">
                    "หนังสือสถิติของโรงพยาบาลตากสินเป็นเอกสารที่รวบรวมข้อมูลสถิติและรายงานประจำปีเกี่ยวกับการดำเนินงานของโรงพยาบาล ซึ่งรวมถึงข้อมูลเกี่ยวกับจำนวนผู้ป่วย การให้บริการทางการแพทย์ และผลการดำเนินงานต่าง ๆ ของโรงพยาบาล"
                </p>
                <p class="text-sm text-slate-700 leading-relaxed">
                    "หนังสือสถิติเป็นเครื่องมือสำคัญในการวิเคราะห์และประเมินผลการดำเนินงานของโรงพยาบาล เพื่อให้สามารถปรับปรุงและพัฒนาการให้บริการทางการแพทย์ให้มีคุณภาพสูงขึ้น"
                </p>
            </div>
        </div>
    }
}
