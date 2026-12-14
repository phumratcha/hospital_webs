use leptos::prelude::*;

#[derive(Clone)]
struct NewsItem {
    date: &'static str,
    title: &'static str,
    summary: &'static str,
}

#[component]
pub fn NewsPage() -> impl IntoView {
    let news_list = vec![
        NewsItem {
            date: "14 ธ.ค. 2569",
            title: "แจ้งปรับปรุงช่องทางการให้บริการข้อมูลผู้ป่วย",
            summary: "เพิ่มความสะดวกในการค้นหาข้อมูลคลินิกและประกาศสำคัญบนเว็บไซต์",
        },
        NewsItem {
            date: "10 ธ.ค. 2569",
            title: "ประกาศตารางการให้บริการช่วงวันหยุดราชการ",
            summary: "ตรวจสอบหน่วยบริการฉุกเฉินและคลินิกที่เปิดให้บริการตามกำหนดการ",
        },
    ];

    view! {
        <div class="space-y-6">
            <div>
                <h1 class="text-2xl font-bold text-slate-900">"ข่าวประชาสัมพันธ์"</h1>
                <p class="text-sm text-slate-600 mt-1">
                    "รวมข่าวสารและประกาศสำคัญสำหรับผู้รับบริการ"
                </p>
            </div>

            <div class="space-y-4">
                {news_list
                    .into_iter()
                    .map(|item| {
                        view! {
                            <article class="rounded-xl bg-white border border-slate-200 p-5 shadow-2xs hover:border-blue-300 transition space-y-2">
                                <span class="inline-block rounded-md bg-blue-50 text-blue-800 px-2.5 py-1 text-xs font-semibold">
                                    {item.date}
                                </span>
                                <h2 class="text-lg font-bold text-slate-900">
                                    {item.title}
                                </h2>
                                <p class="text-sm text-slate-600 leading-relaxed">
                                    {item.summary}
                                </p>
                            </article>
                        }
                    })
                    .collect_view()}
            </div>
        </div>
    }
}
