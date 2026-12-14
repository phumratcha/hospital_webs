use leptos::prelude::*;
use leptos_router::components::A;

#[component]
pub fn Navbar() -> impl IntoView {
    let (is_open, set_is_open) = signal(false);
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
                    <div class="relative">
                        <button
                            type="button"
                            on:click=move |_| set_is_open.update(|open| *open = !*open)
                            class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-gray-200 hover:text-white hover:bg-gray-800 transition cursor-pointer"
                        >
                            <span>"บริการทางการแพทย์"</span>
                            <span class="text-xs">"▾"</span>
                        </button>

                        <Show when=move || is_open.get()>
                            <div
                                on:click=move |_| set_is_open.set(false)
                                class="absolute right-0 mt-2 w-52 rounded-xl bg-white text-gray-800 shadow-lg border border-gray-200 py-1.5 z-30"
                            >
                                <A
                                    href="/about_hospital/history"
                                    attr:class="block px-4 py-2 text-sm hover:bg-gray-100 hover:text-gray-950 transition"
                                >
                                    "ประวัติโรงพยาบาล"
                                </A>
                                <A
                                    href="/about_hospital/vision"
                                    attr:class="block px-4 py-2 text-sm hover:bg-gray-100 hover:text-gray-950 transition"
                                >
                                    "วิสัยทัศน์พันธกิจ"
                                </A>
                                <A
                                    href="/clinics"
                                    attr:class="block px-4 py-2 text-sm hover:bg-gray-100 hover:text-gray-950 transition"
                                >
                                    "ผังการบริหาร"
                                </A>
                                <A
                                    href="/news"
                                    attr:class="block px-4 py-2 text-sm hover:bg-gray-100 hover:text-gray-950 transition"
                                >
                                    "มูลนิธิโรงพยาบาล"
                                </A>
                                <A
                                    href="/clinics"
                                    attr:class="block px-4 py-2 text-sm hover:bg-gray-100 hover:text-gray-950 transition"
                                >
                                    "แผนที่โรงพยาบาล"
                                </A>
                                <A
                                    href="/news"
                                    attr:class="block px-4 py-2 text-sm hover:bg-gray-100 hover:text-gray-950 transition"
                                >
                                    "แผนยุทธศาสตร์และการพัฒนาโรงพยาบาลตากสิน"
                                </A>
                                <A
                                    href="/news"
                                    attr:class="block px-4 py-2 text-sm hover:bg-gray-100 hover:text-gray-950 transition"
                                >
                                    "แผนปฏิบัติราชการโรงพยาบาลตากสิน"
                                </A>
                                <A
                                    href="/news"
                                    attr:class="block px-4 py-2 text-sm hover:bg-gray-100 hover:text-gray-950 transition"
                                >
                                    "หนังสือสถิติ"
                                </A>
                                <A
                                    href="/news"
                                    attr:class="block px-4 py-2 text-sm hover:bg-gray-100 hover:text-gray-950 transition"
                                >
                                    "โครงสร้างองค์กร"
                                </A>
                                <A
                                    href="/news"
                                    attr:class="block px-4 py-2 text-sm hover:bg-gray-100 hover:text-gray-950 transition"
                                >
                                    "E-Book"
                                </A>
                            </div>
                        </Show>
                    </div>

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
