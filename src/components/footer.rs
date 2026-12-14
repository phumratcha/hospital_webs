use leptos::prelude::*;

#[component]
pub fn Footer() -> impl IntoView {
    view! {
        <footer class="bg-white border-t border-slate-200 mt-14">
            <div class="max-w-6xl mx-auto px-4 sm:px-6 py-6 flex flex-col sm:flex-row items-center justify-between gap-2 text-sm text-slate-600">
                <div class="font-semibold text-slate-800">
                    "โรงพยาบาลตากสิน"
                </div>
                <div class="text-xs sm:text-sm text-slate-500">
                    "ระบบข้อมูลบริการและข่าวประชาสัมพันธ์ • พัฒนาด้วย Rust & Leptos"
                </div>
            </div>
        </footer>
    }
}
