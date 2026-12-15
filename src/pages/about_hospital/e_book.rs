use leptos::prelude::*;

#[component]
pub fn EBookPage() -> impl IntoView {
    view! {
        <div class="space-y-8">
            <div>
                <h1 class="text-2xl font-bold text-slate-900">"E-Book โรงพยาบาลตากสิน"</h1>
                <p class="text-sm text-slate-600 mt-1">
                    "หนังสืออิเล็กทรอนิกส์เกี่ยวกับโรงพยาบาลตากสิน"
                </p>
            </div>

            <div class="space-y-4">
                <p class="text-sm text-slate-700 leading-relaxed">
                    "E-Book โรงพยาบาลตากสินเป็นแหล่งข้อมูลที่ให้ความรู้เกี่ยวกับประวัติศาสตร์ การบริหารจัดการ และวิสัยทัศน์ของโรงพยาบาลตากสิน ผู้สนใจสามารถเข้าถึงข้อมูลนี้ได้อย่างสะดวกและรวดเร็วผ่านทางเว็บไซต์ของโรงพยาบาล"
                </p>
                <p class="text-sm text-slate-700 leading-relaxed">
                    "E-Book นี้ยังมีเนื้อหาที่ครอบคลุมเกี่ยวกับการให้บริการทางการแพทย์ การวิจัย และการพัฒนาบุคลากรทางการแพทย์ เพื่อให้ผู้สนใจสามารถเข้าใจและเรียนรู้เกี่ยวกับโรงพยาบาลตากสินได้อย่างลึกซึ้ง"
                </p>
            </div>
        </div>
    }
}
