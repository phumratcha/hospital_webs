use leptos::prelude::*;

#[component]
pub fn Footer() -> impl IntoView {
    view! {
        <footer class="bg-white border-t border-gray-200 mt-20">
            <div class="max-w-6xl mx-auto px-4 sm:px-6 py-6 flex flex-col sm:flex-row items-start justify-between gap-2 ">
                <div class="font-semibold text-gray-800 flex flex-col">
                    <div class="text-lg sm:text-xl text-gray-900 items-start flex">
                    "โรงพยาบาลตากสิน สำนักการแพทย์กรุงเทพมหานคร"
                    </div>
                    <div class="flex-row justify-between gap-2 items-start flex mt-1">
                        <svg
                            class="w-5 h-5 text-gray-600 shrink-0"
                            xmlns="http://www.w3.org/2000/svg"
                            width="24"
                            height="24"
                            viewBox="0 0 24 24"
                            fill="none"
                            stroke="currentColor"
                            stroke-width="2"
                            stroke-linecap="round"
                            stroke-linejoin="round"
                            href="https://maps.app.goo.gl/RRqNCJrha6Tr67rq7"
                        >
                            <path d="M20 10c0 4.993-5.539 10.193-7.399 11.799a1 1 0 0 1-1.202 0C9.539 20.193 4 14.993 4 10a8 8 0 0 1 16 0" />
                            <circle cx="12" cy="10" r="3" />
                        </svg>
                        <a target="_blank"
                            rel="noopener noreferrer"
                            class="text-xs sm:text-sm text-gray-600 hover:text-gray-400 items-start"
                            href="https://maps.app.goo.gl/RRqNCJrha6Tr67rq7" >
                        "โรงพยาบาลตากสิน เลขที่ 543 ถ.สมเด็จเจ้าพระยา แขวงคลองสาน เขตคลองสาน กรุงเทพ 10600"
                        </a>
                    </div>

                </div>
                <div class="text-xs sm:text-sm text-gray-500">
                    "ระบบข้อมูลบริการและข่าวประชาสัมพันธ์ • พัฒนาด้วย Rust & Leptos"
                </div>
            </div>
        </footer>
    }
}
