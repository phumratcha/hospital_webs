use leptos::prelude::*;
use leptos_router::components::A;

use crate::pages::news::information_center::InformationCenterPage;

#[component]
pub fn KnowHospitalDropdown() -> impl IntoView {
    let (is_open, set_is_open) = signal(false);

    view! {
        <div
            class="relative"
            on:mouseenter=move |_| set_is_open.set(true)
            on:mouseleave=move |_| set_is_open.set(false)
        >
            <button
                type="button"
                on:click=move |_| set_is_open.update(|open| *open = !*open)
                class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-gray-200 hover:text-white hover:bg-gray-800 transition cursor-pointer"
            >
                <span>"รู้จักโรงพยาบาลตากสิน"</span>
                <span class="text-xs">"▾"</span>
            </button>

            <Show when=move || is_open.get()>
                <div
                    on:click=move |_| set_is_open.set(false)
                    class="absolute right-0 mt-0.5 w-64 rounded-xl bg-white text-gray-800 shadow-lg border border-gray-200 py-1.5 z-30"
                >
                    <A
                        href="/about_hospital/history"
                        attr:class="block px-4 py-2 text-sm hover:bg-gray-100 hover:text-gray-950 transition"
                    >
                        "ประวัติโรงพยาบาล"
                    </A>
                    <A
                        href="/about_hospital/visions"
                        attr:class="block px-4 py-2 text-sm hover:bg-gray-100 hover:text-gray-950 transition"
                    >
                        "วิสัยทัศน์พันธกิจ"
                    </A>
                    <A
                        href="/about_hospital/management_structure"
                        attr:class="block px-4 py-2 text-sm hover:bg-gray-100 hover:text-gray-950 transition"
                    >
                        "ผังการบริหาร"
                    </A>
                    <A
                        href="/about_hospital/foundation"
                        attr:class="block px-4 py-2 text-sm hover:bg-gray-100 hover:text-gray-950 transition"
                    >
                        "มูลนิธิโรงพยาบาล"
                    </A>
                    <A
                        href="/about_hospital/map"
                        attr:class="block px-4 py-2 text-sm hover:bg-gray-100 hover:text-gray-950 transition"
                    >
                        "แผนที่โรงพยาบาล"
                    </A>
                    <A
                        href="/about_hospital/strategic_development_plan"
                        attr:class="block px-4 py-2 text-sm hover:bg-gray-100 hover:text-gray-950 transition"
                    >
                        "แผนยุทธศาสตร์และการพัฒนาโรงพยาบาลตากสิน"
                    </A>
                    <A
                        href="/about_hospital/operational_plan"
                        attr:class="block px-4 py-2 text-sm hover:bg-gray-100 hover:text-gray-950 transition"
                    >
                        "แผนปฏิบัติราชการโรงพยาบาลตากสิน"
                    </A>
                    <A
                        href="/about_hospital/statistic_book"
                        attr:class="block px-4 py-2 text-sm hover:bg-gray-100 hover:text-gray-950 transition"
                    >
                        "หนังสือสถิติ"
                    </A>
                    <A
                        href="/about_hospital/organizational_structure"
                        attr:class="block px-4 py-2 text-sm hover:bg-gray-100 hover:text-gray-950 transition"
                    >
                        "โครงสร้างองค์กร"
                    </A>
                    <A
                        href="/about_hospital/e_book"
                        attr:class="block px-4 py-2 text-sm hover:bg-gray-100 hover:text-gray-950 transition"
                    >
                        "E-Book"
                    </A>
                </div>
            </Show>
        </div>
    }
}

#[component]
pub fn DoctorScheduleDropdown() -> impl IntoView {
    let (is_open, set_is_open) = signal(false);

    view! {
        <div
            class="relative"
            on:mouseenter=move |_| set_is_open.set(true)
            on:mouseleave=move |_| set_is_open.set(false)
        >
            <button
                type="button"
                on:click=move |_| set_is_open.update(|open| *open = !*open)
                class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-gray-200 hover:text-white hover:bg-gray-800 transition cursor-pointer"
            >
                <span>"ตารางออกตรวจแพทย์"</span>
                <span class="text-xs">"▾"</span>
            </button>

            <Show when=move || is_open.get()>
                <div
                    on:click=move |_| set_is_open.set(false)
                    class="absolute right-0 mt-0.5 w-52 rounded-xl bg-white text-gray-800 shadow-lg border border-gray-200 py-1.5 z-30"
                >
                    <a
                        href="https://script.google.com/macros/s/AKfycbzrmoDk50YvYlRH6KCk1wPmRo7DD_ASpB_rv425epmL91Yxku9NC4VwatlPq9esHO7d/exec"
                        target="_blank"
                        rel="noopener noreferrer"
                        class="block px-4 py-2 text-sm hover:bg-gray-100 hover:text-gray-950 transition"
                    >
                        "ตารางออกหน่วยแพทย์"
                    </a>
                    <A
                        href="/doctor_schedule/doctor_name"
                        attr:class="block px-4 py-2 text-sm hover:bg-gray-100 hover:text-gray-950 transition"
                    >
                        "รายชื่อแพทย์"
                    </A>
                </div>
            </Show>
        </div>
    }
}

#[component]

pub fn NewsDropdown() -> impl IntoView {
    let (is_open, set_is_open) = signal(false);

    view! {
        <div
            class="relative"
            on:mouseenter=move |_| set_is_open.set(true)
            on:mouseleave=move |_| set_is_open.set(false)
        >
            <button
                type="button"
                on:click=move |_| set_is_open.update(|open| *open = !*open)
                class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-gray-200 hover:text-white hover:bg-gray-800 transition cursor-pointer"
            >
                <span>"ข่าวสาร"</span>
                <span class="text-xs">"▾"</span>
            </button>

            <Show when=move || is_open.get()>
                <div
                    on:click=move |_| set_is_open.set(false)
                    class="absolute right-0 mt-0.5 w-52 rounded-xl bg-white text-gray-800 shadow-lg border border-gray-200 py-1.5 z-30"
                >
                    <InformationCenterPage />
                    <A
                        href="/news/announcement"
                        attr:class="block px-4 py-2 text-sm hover:bg-gray-100 hover:text-gray-950 transition"
                    >
                        "ประกาศสำคัญ"
                    </A>
                </div>
            </Show>
        </div>
    }
}
