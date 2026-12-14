use leptos::prelude::*;

#[derive(Clone)]
struct ClinicItem {
    name: &'static str,
    schedule: &'static str,
    location: &'static str,
}

#[component]
pub fn ClinicsPage() -> impl IntoView {
    let (query, set_query) = signal(String::new());

    let clinics = vec![
        ClinicItem {
            name: "คลินิกอายุรกรรม",
            schedule: "จันทร์ - ศุกร์ 08:00 - 16:00 น.",
            location: "อาคารผู้ป่วยนอก ชั้น 2",
        },
        ClinicItem {
            name: "คลินิกศัลยกรรม",
            schedule: "จันทร์ - พฤหัสบดี 08:30 - 15:30 น.",
            location: "อาคารผู้ป่วยนอก ชั้น 3",
        },
        ClinicItem {
            name: "คลินิกทันตกรรม",
            schedule: "จันทร์ - ศุกร์ 08:00 - 16:00 น.",
            location: "ศูนย์ทันตกรรม ชั้น 1",
        },
    ];

    let filtered = move || {
        let q = query.get().trim().to_lowercase();
        if q.is_empty() {
            clinics.clone()
        } else {
            clinics
                .iter()
                .filter(|c| {
                    c.name.to_lowercase().contains(&q)
                        || c.location.to_lowercase().contains(&q)
                })
                .cloned()
                .collect::<Vec<_>>()
        }
    };

    view! {
        <div class="space-y-6">
            <div class="flex flex-col sm:flex-row sm:items-end justify-between gap-4">
                <div>
                    <h1 class="text-2xl font-bold text-slate-900">"คลินิกและบริการ"</h1>
                    <p class="text-sm text-slate-600 mt-1">
                        "พิมพ์ชื่อคลินิกหรือชื่ออาคารเพื่อกรองรายการที่ต้องการ"
                    </p>
                </div>

                <input
                    type="text"
                    placeholder="ค้นหาคลินิก เช่น อายุรกรรม, ทันตกรรม..."
                    prop:value=move || query.get()
                    on:input=move |ev| set_query.set(event_target_value(&ev))
                    class="w-full sm:w-80 rounded-xl bg-white border border-slate-300 px-4 py-2.5 text-sm text-slate-900 placeholder:text-slate-400 shadow-2xs focus:outline-none focus:ring-2 focus:ring-blue-500 focus:border-blue-500"
                />
            </div>

            <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
                <For
                    each=filtered
                    key=|item| item.name
                    children=move |item| {
                        view! {
                            <div class="rounded-xl bg-white border border-slate-200 p-5 shadow-2xs hover:border-blue-300 transition space-y-2">
                                <h2 class="text-base font-bold text-blue-950">{item.name}</h2>
                                <p class="text-sm text-slate-700">
                                    <span class="font-medium text-slate-900">"เวลาทำการ: "</span>
                                    {item.schedule}
                                </p>
                                <p class="text-sm text-slate-600">
                                    <span class="font-medium text-slate-900">"สถานที่: "</span>
                                    {item.location}
                                </p>
                            </div>
                        }
                    }
                />
            </div>
        </div>
    }
}