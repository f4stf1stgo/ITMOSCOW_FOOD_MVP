mod api;

use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlInputElement;
use yew::prelude::*;

#[derive(Clone, PartialEq)]
enum Tab { Menu, Rules, Run, Stats, Containers }

#[function_component(App)]
fn app() -> Html {
    let token = use_state(|| {
        web_sys::window().unwrap().local_storage().unwrap().unwrap()
            .get_item("jwt").unwrap().unwrap_or_default()
    });
    let tab = use_state(|| Tab::Rules);

    if token.is_empty() {
        return html! { <Login on_login={let t = token.clone();
            Callback::from(move |v: String| t.set(v))} /> };
    }

    let mk = |t: Tab| { let tab = tab.clone();
        Callback::from(move |_| tab.set(t.clone())) };

    html! {
        <div style="font-family:sans-serif;max-width:1100px;margin:auto;padding:16px">
            <header style="display:flex;gap:8px;border-bottom:1px solid #ccc;padding-bottom:8px">
                <button onclick={mk(Tab::Menu)}>{ "Меню" }</button>
                <button onclick={mk(Tab::Rules)}>{ "Правила" }</button>
                <button onclick={mk(Tab::Run)}>{ "Распределение" }</button>
                <button onclick={mk(Tab::Stats)}>{ "Сводка" }</button>
                <button onclick={mk(Tab::Containers)}>{ "Контейнеры" }</button>
            </header>
            {
                match *tab {
                    Tab::Rules => html! { <Rules/> },
                    Tab::Run => html! { <Run/> },
                    Tab::Containers => html! { <Containers/> },
                    _ => html! { <p>{ "Экран в разработке" }</p> },
                }
            }
        </div>
    }
}

#[derive(Properties, PartialEq)]
struct LoginProps { pub on_login: Callback<String> }

#[function_component(Login)]
fn login(props: &LoginProps) -> Html {
    let id = use_state(String::new);
    let err = use_state(|| None::<String>);
    let onsubmit = {
        let id = id.clone(); let err = err.clone(); let cb = props.on_login.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            let id = (*id).clone(); let err = err.clone(); let cb = cb.clone();
            spawn_local(async move {
                #[derive(serde::Serialize)] struct B<'a> { external_id: &'a str }
                #[derive(serde::Deserialize)] struct R { token: String }
                match gloo_net::http::Request::post("/api/auth/login")
                    .json(&B { external_id: &id }).unwrap()
                    .send().await
                {
                    Ok(r) if r.ok() => {
                        let resp: R = r.json().await.unwrap();
                        web_sys::window().unwrap().local_storage().unwrap().unwrap()
                            .set_item("jwt", &resp.token).unwrap();
                        cb.emit(resp.token);
                    }
                    _ => err.set(Some("неверный ID".into())),
                }
            });
        })
    };
    html! {
        <form {onsubmit} style="max-width:360px;margin:20vh auto;font-family:sans-serif">
            <h2>{ "Админ · вход" }</h2>
            <input value={(*id).clone()} placeholder="external_id"
                oninput={Callback::from({let i=id.clone(); move |e: InputEvent| {
                    i.set(e.target_unchecked_into::<HtmlInputElement>().value()) })} />
            <button type="submit">{ "Войти" }</button>
            if let Some(e) = &*err { <p style="color:red">{ e }</p> }
        </form>
    }
}

#[function_component(Rules)]
fn rules() -> Html {
    let w1 = use_state(|| "0.45".to_string());
    let w2 = use_state(|| "0.45".to_string());
    let w3 = use_state(|| "0.10".to_string());
    let msg = use_state(|| None::<String>);
    let current = use_state(|| None::<serde_json::Value>);

    {
        let current = current.clone();
        use_effect_with((), move |_| {
            spawn_local(async move {
                if let Ok(v) = api::get_rules().await { current.set(Some(v)); }
            });
            || ()
        });
    }

    let save = {
        let w1 = w1.clone(); let w2 = w2.clone(); let w3 = w3.clone();
        let msg = msg.clone(); let current = current.clone();
        Callback::from(move |_| {
            let a: f64 = w1.parse().unwrap_or(0.0);
            let b: f64 = w2.parse().unwrap_or(0.0);
            let c: f64 = w3.parse().unwrap_or(0.0);
            let msg = msg.clone(); let current = current.clone();
            spawn_local(async move {
                let body = serde_json::json!({
                    "name": format!("custom {}/{}/{}", a, b, c),
                    "weights": [a, b, c]
                });
                match api::set_rules(&body).await {
                    Ok(()) => {
                        msg.set(Some("Правило сохранено".into()));
                        if let Ok(v) = api::get_rules().await { current.set(Some(v)); }
                    }
                    Err(e) => msg.set(Some(format!("Ошибка: {e}"))),
                }
            });
        })
    };

    html! {
        <div>
            <h3>{ "Правило квот (активное для всех)" }</h3>
            if let Some(c) = &*current {
                <div style="background:#eef;padding:8px;margin-bottom:12px">
                    { "Сейчас: " } <b>{ c["name"].as_str().unwrap_or("—") }</b>
                    { " = " }
                    { c["weights"].as_array()
                        .map(|a| a.iter().map(|x| x.as_f64().unwrap_or(0.0).to_string())
                            .collect::<Vec<_>>().join(" / "))
                        .unwrap_or_default() }
                </div>
            }
            <div style="display:flex;gap:8px;margin-bottom:12px">
                <button onclick={let a=w1.clone(); let b=w2.clone(); let c=w3.clone();
                    Callback::from(move |_| { a.set("0.45".into()); b.set("0.45".into()); c.set("0.10".into()); })}
                >{ "45 / 45 / 10" }</button>
                <button onclick={let a=w1.clone(); let b=w2.clone(); let c=w3.clone();
                    Callback::from(move |_| { a.set("0.333".into()); b.set("0.333".into()); c.set("0.334".into()); })}
                >{ "33 / 33 / 33" }</button>
            </div>
            <div style="display:flex;gap:8px;align-items:center;margin-bottom:12px">
                <input value={(*w1).clone()} style="width:80px"
                    oninput={Callback::from({let s=w1.clone(); move |e: InputEvent| {
                        s.set(e.target_unchecked_into::<HtmlInputElement>().value()) })} />
                <span>{ "/" }</span>
                <input value={(*w2).clone()} style="width:80px"
                    oninput={Callback::from({let s=w2.clone(); move |e: InputEvent| {
                        s.set(e.target_unchecked_into::<HtmlInputElement>().value()) })} />
                <span>{ "/" }</span>
                <input value={(*w3).clone()} style="width:80px"
                    oninput={Callback::from({let s=w3.clone(); move |e: InputEvent| {
                        s.set(e.target_unchecked_into::<HtmlInputElement>().value()) })} />
                <button onclick={save}>{ "Сохранить" }</button>
            </div>
            if let Some(m) = &*msg { <p style="color:#080">{ m }</p> }
        </div>
    }
}

#[function_component(Run)]
fn run() -> Html {
    let date = use_state(|| chrono::Local::now().format("%Y-%m-%d").to_string());
    let stream = use_state(String::new);
    let result = use_state(|| None::<serde_json::Value>);
    let msg = use_state(|| None::<String>);

    let go = {
        let date = date.clone(); let stream = stream.clone();
        let result = result.clone(); let msg = msg.clone();
        Callback::from(move |_| {
            let d = (*date).clone(); let s = (*stream).clone();
            let result = result.clone(); let msg = msg.clone();
            spawn_local(async move {
                let body = serde_json::json!({ "date": d, "stream_id": s });
                match api::run_distribution(&body).await {
                    Ok(v) => { result.set(Some(v)); msg.set(None); }
                    Err(e) => msg.set(Some(format!("Ошибка: {e}"))),
                }
            });
        })
    };

    html! {
        <div>
            <h3>{ "Запустить распределение" }</h3>
            <div style="display:flex;gap:8px;margin-bottom:12px">
                <input value={(*date).clone()}
                    oninput={Callback::from({let s=date.clone(); move |e: InputEvent| {
                        s.set(e.target_unchecked_into::<HtmlInputElement>().value()) })} />
                <input placeholder="stream_id (uuid)" value={(*stream).clone()} style="width:320px"
                    oninput={Callback::from({let s=stream.clone(); move |e: InputEvent| {
                        s.set(e.target_unchecked_into::<HtmlInputElement>().value()) })} />
                <button onclick={go}>{ "Запустить" }</button>
            </div>
            if let Some(m) = &*msg { <p style="color:#c00">{ m }</p> }
            if let Some(r) = &*result {
                <pre style="background:#f4f4f4;padding:12px">
                    { serde_json::to_string_pretty(r).unwrap_or_default() }
                </pre>
            }
        </div>
    }
}

#[function_component(Containers)]
fn containers() -> Html {
    let date = use_state(|| chrono::Local::now().format("%Y-%m-%d").to_string());
    let items = use_state(Vec::<serde_json::Value>::new());
    let load = { let date = date.clone(); let items = items.clone();
        Callback::from(move |_| {
            let d = (*date).clone(); let items = items.clone();
            spawn_local(async move {
                if let Ok(v) = api::containers(&d).await {
                    if let Some(a) = v.as_array() { items.set(a.clone()); }
                }
            });
        }) };
    html! {
        <div>
            <h3>{ "Контейнеры" }</h3>
            <div style="display:flex;gap:8px;margin-bottom:12px">
                <input value={(*date).clone()}
                    oninput={Callback::from({let s=date.clone(); move |e: InputEvent| {
                        s.set(e.target_unchecked_into::<HtmlInputElement>().value()) })} />
                <button onclick={load}>{ "Загрузить" }</button>
            </div>
            <ul>{ for items.iter().map(|c| html!{ <li>{ c["label"].as_str().unwrap_or("?") }</li> }) }</ul>
        </div>
    }
}

fn main() { yew::Renderer::<App>::new().render(); }
