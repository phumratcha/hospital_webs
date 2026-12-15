use leptos::prelude::*;
use leptos_router::components::A;

use crate::components::dropdown_nav::{DoctorScheduleDropdown, KnowHospitalDropdown};

#[component]
pub fn Navbar() -> impl IntoView {
    view! {
        <header class="sticky top-0 z-20 bg-gray-950 text-white shadow-sm border-b border-gray-900">
            <div class="max-w-6xl mx-auto px-4 sm:px-6 h-16 flex items-center justify-between gap-4">
                <A
                    href="/"
                    attr:class="flex items-center gap-2.5 text-base sm:text-lg font-bold tracking-tight text-white hover:text-gray-200 transition"
                >
                    <img src="/favicon.ico" role="img" alt="โรงพยาบาลตากสิน" class="w-10 h-10 sm:w-10 sm:h-10"/>
                    <span>"โรงพยาบาลตากสิน"</span>
                </A>

                <nav class="flex items-center gap-2 sm:gap-6 text-sm font-medium">
                    <A
                        href="/"
                        attr:class="px-3 py-1.5 rounded-lg text-gray-200 hover:text-white hover:bg-gray-800 transition"
                    >
                        "หน้าแรก"
                    </A>
                    <KnowHospitalDropdown />
                    <DoctorScheduleDropdown />
                    <A
                        href="/news"
                        attr:class="px-3 py-1.5 rounded-lg text-gray-200 hover:text-white hover:bg-gray-800 transition"
                    >
                        "ข่าวสาร"
                    </A>
                </nav>
            </div>
        </header>
    }
}
