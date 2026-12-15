use leptos::prelude::*;

#[component]
pub fn OperationalPlanPage() -> impl IntoView {
    view! {
        <div class="space-y-8">
            <div>
                <h1 class="text-2xl font-bold text-slate-900">"แผนปฏิบัติการโรงพยาบาล"</h1>
                <p class="text-sm text-slate-600 mt-1">
                    "แผนงานและเป้าหมายของโรงพยาบาลตากสิน"
                </p>
            </div>

            <div class="space-y-4">
                <p class="text-sm text-slate-700 leading-relaxed">
                    "แผนปฏิบัติการของโรงพยาบาลตากสินมีจุดประสงค์เพื่อให้บริการทางการแพทย์ที่มีคุณภาพ สร้างความพึงพอใจให้กับผู้ป่วยและชุมชน รวมถึงพัฒนาบุคลากรทางการแพทย์อย่างต่อเนื่อง"
                </p>
                <p class="text-sm text-slate-700 leading-relaxed">
                    "แผนนี้ยังเน้นการใช้เทคโนโลยีสารสนเทศในการบริหารจัดการและให้บริการ เพื่อเพิ่มประสิทธิภาพและความสะดวกในการเข้าถึงบริการของโรงพยาบาล"
                </p>
            </div>
        </div>
    }
}
