use leptos::prelude::*;
use leptos_router::components::A;

#[component]
pub fn HomePage() -> impl IntoView {
    view! {
        <div class="space-y-8">
            <section class="rounded-2xl bg-gradient-to-r from-blue-900 via-blue-800 to-teal-800 text-white p-6 sm:p-10 shadow-sm">
                <span class="inline-block rounded-full bg-white/15 px-3 py-1 text-xs font-medium text-teal-200 mb-3">
                    "บริการข้อมูลสำหรับผู้รับบริการ"
                </span>
                <h1 class="text-2xl sm:text-3xl font-bold tracking-tight mb-3">
                    "ศูนย์ข้อมูลบริการและข่าวประชาสัมพันธ์โรงพยาบาล"
                </h1>
                <p class="text-sm sm:text-base text-blue-100 max-w-2xl mb-6 leading-relaxed">
                    "ตรวจสอบรายชื่อคลินิกเฉพาะทาง เวลาให้บริการ และติดตามประกาศสำคัญของหน่วยงานได้สะดวกในหน้าเดียว"
                </p>
                <div class="flex flex-wrap gap-3">
                    <A
                        href="/clinics"
                        attr:class="inline-flex items-center justify-center rounded-xl bg-white text-blue-950 px-5 py-2.5 text-sm font-semibold hover:bg-blue-50 transition"
                    >
                        "ค้นหาคลินิกและบริการ"
                    </A>
                    <A
                        href="/news"
                        attr:class="inline-flex items-center justify-center rounded-xl bg-blue-950/50 text-white border border-white/25 px-5 py-2.5 text-sm font-semibold hover:bg-blue-950/75 transition"
                    >
                        "ดูข่าวประชาสัมพันธ์"
                    </A>
                </div>
            </section>

            <section class="grid grid-cols-1 md:grid-cols-3 gap-5">
                <div class="rounded-xl bg-white border border-slate-200 p-5 shadow-xs hover:border-blue-300 transition">
                    <div class="text-xs font-semibold uppercase tracking-wider text-teal-700 mb-1">
                        "01 • บริการทั่วไป"
                    </div>
                    <h2 class="text-lg font-bold text-slate-900 mb-1.5">
                        "ผู้ป่วยนอก (OPD)"
                    </h2>
                    <p class="text-sm text-slate-600 leading-relaxed">
                        "ขั้นตอนการลงทะเบียน ตรวจรักษา และรับยาสำหรับผู้มารับบริการทั่วไป"
                    </p>
                </div>

                <div class="rounded-xl bg-white border border-slate-200 p-5 shadow-xs hover:border-blue-300 transition">
                    <div class="text-xs font-semibold uppercase tracking-wider text-blue-700 mb-1">
                        "02 • แผนกเฉพาะทาง"
                    </div>
                    <h2 class="text-lg font-bold text-slate-900 mb-1.5">
                        "คลินิกและศูนย์บริการ"
                    </h2>
                    <p class="text-sm text-slate-600 leading-relaxed">
                        "ค้นหาคลินิกเฉพาะทาง วันเวลาเปิดทำการ และตำแหน่งอาคารให้บริการ"
                    </p>
                </div>

                <div class="rounded-xl bg-white border border-slate-200 p-5 shadow-xs hover:border-blue-300 transition">
                    <div class="text-xs font-semibold uppercase tracking-wider text-indigo-700 mb-1">
                        "03 • อัปเดตล่าสุด"
                    </div>
                    <h2 class="text-lg font-bold text-slate-900 mb-1.5">
                        "ข่าวสารและประกาศ"
                    </h2>
                    <p class="text-sm text-slate-600 leading-relaxed">
                        "ติดตามข่าวประชาสัมพันธ์ ประกาศสำคัญ และตารางการให้บริการพิเศษ"
                    </p>
                </div>
            </section>
        </div>
    }
}
