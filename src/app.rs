use leptos::prelude::*;
use leptos_meta::{provide_meta_context, MetaTags, Stylesheet, Title};
use leptos_router::{
    components::{Route, Router, Routes},
    StaticSegment,
};

use crate::components::{footer::Footer, navbar::Navbar};
use crate::pages::{
    about_hospital::{
        e_book::EBookPage, foundation::FoundationPage, history::HistoryPage,
        management_structure::ManagementStructurePage, map::MapPage,
        operational_plan::OperationalPlanPage,
        organizational_structure::OrganizationalStructurePage, statistic_book::StatisticBookPage,
        strategic_development_plan::StrategicDevelopmentPlanPage, visions::VisionPage,
    },
    clinics::ClinicsPage,
    doctor_schedule::doctor_name::DoctorNamePage,
    home::HomePage,
    news::NewsPage,
};

pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="th">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <link rel="icon" type="image/x-icon" href="/favicon.ico"/>
                <AutoReload options=options.clone() />
                <HydrationScripts options/>
                <MetaTags/>
            </head>
            <body>
                <App/>
            </body>
        </html>
    }
}

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    view! {
        <Stylesheet id="leptos" href="/pkg/hospital_web.css" />
        <Title text="โรงพยาบาลตากสิน" />

        <Router>
            <div class="min-h-screen flex flex-col bg-slate-50 text-slate-900">
                <Navbar />

                <main class="flex-1 max-w-6xl w-full mx-auto px-4 sm:px-6 py-8">
                    <Routes fallback=|| {
                        view! {
                            <div class="rounded-2xl bg-white border border-slate-200 py-16 px-6 text-center space-y-2">
                                <p class="text-sm font-semibold text-blue-700">"404"</p>
                                <h1 class="text-xl font-bold text-slate-900">
                                    "ไม่พบหน้าที่ต้องการ"
                                </h1>
                                <p class="text-sm text-slate-500">
                                    "ตรวจสอบที่อยู่ URL อีกครั้ง หรือกลับไปยังหน้าแรก"
                                </p>
                            </div>
                        }
                    }>
                        <Route path=StaticSegment("") view=HomePage />
                        <Route path=StaticSegment("clinics") view=ClinicsPage />
                        <Route path=StaticSegment("news") view=NewsPage />
                        <Route path=(StaticSegment("about_hospital"), StaticSegment("history")) view=HistoryPage />
                        <Route path=(StaticSegment("about_hospital"), StaticSegment("visions")) view=VisionPage />
                        <Route path=(StaticSegment("about_hospital"), StaticSegment("foundation")) view=FoundationPage />
                        <Route path=(StaticSegment("about_hospital"), StaticSegment("map")) view=MapPage />
                        <Route path=(StaticSegment("about_hospital"), StaticSegment("strategic_development_plan")) view=StrategicDevelopmentPlanPage />
                        <Route path=(StaticSegment("about_hospital"), StaticSegment("operational_plan")) view=OperationalPlanPage />
                        <Route path=(StaticSegment("about_hospital"), StaticSegment("statistic_book")) view=StatisticBookPage />
                        <Route path=(StaticSegment("about_hospital"), StaticSegment("organizational_structure")) view=OrganizationalStructurePage />
                        <Route path=(StaticSegment("about_hospital"), StaticSegment("e_book")) view=EBookPage />
                        <Route path=(StaticSegment("about_hospital"), StaticSegment("management_structure")) view=ManagementStructurePage />
                        <Route path=(StaticSegment("doctor_schedule"), StaticSegment("doctor_name")) view=DoctorNamePage />
                    </Routes>
                </main>

                <Footer />
            </div>
        </Router>
    }
}
