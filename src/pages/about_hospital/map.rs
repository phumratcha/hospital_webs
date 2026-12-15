use leptos::prelude::*;

#[component]
pub fn MapPage() -> impl IntoView {
    view! {
        <div class="space-y-8">
            <div>
                <h1 class="text-2xl font-bold text-slate-900">"แผนที่โรงพยาบาล"</h1>
                <p class="text-sm text-slate-600 mt-1">
                    "ตำแหน่งและการเข้าถึงโรงพยาบาลตากสิน"
                </p>
            </div>

            <div class="space-y-4">
                <p class="text-sm text-slate-700 leading-relaxed">
                    "โรงพยาบาลตากสินตั้งอยู่ในพื้นที่กรุงเทพมหานคร โดยมีการเข้าถึงที่สะดวกทั้งทางรถยนต์และระบบขนส่งสาธารณะ ผู้ป่วยสามารถใช้บริการรถประจำทาง รถไฟฟ้า หรือแท็กซี่เพื่อเดินทางมายังโรงพยาบาลได้อย่างง่ายดาย"
                </p>
                <p class="text-sm text-slate-700 leading-relaxed">
                    "สำหรับผู้ที่ต้องการข้อมูลเพิ่มเติมเกี่ยวกับเส้นทางและการเข้าถึงโรงพยาบาล สามารถดูแผนที่และรายละเอียดเพิ่มเติมได้ที่เว็บไซต์ของโรงพยาบาลตากสิน"
                </p>
            </div>
        </div>
    }
}
