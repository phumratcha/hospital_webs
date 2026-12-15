use leptos::prelude::*;
use leptos_router::components::A;

#[component]
pub fn InformationCenterPage() -> impl IntoView {
    view! {
        <A href="/news" attr:class="block px-4 py-2 text-sm hover:bg-gray-100 hover:text-gray-950 transition">
            <span>"ศูนย์ข้อมูลข่าวสาร"</span>
            <span class="text-xs">"▾"</span>
        </A>

    }
}
