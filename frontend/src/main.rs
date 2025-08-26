use yew::prelude::*;
use gloo_net::http::Request;
use web_sys::HtmlInputElement;
use base64::{engine::general_purpose, Engine as _};

#[function_component(App)]
fn app() -> Html {
    let url = use_state(|| "https://example.com/".to_string());
    let response = use_state(|| "".to_string());
    let shortened_url = use_state(|| None::<String>);
    let qr_code = use_state(|| None::<String>); // State to store QR code image

    let oninput = {
        let url = url.clone();
        Callback::from(move |e: InputEvent| {
            if let Some(input) = e.target_dyn_into::<HtmlInputElement>() {
                url.set(input.value());
            }
        })
    };

    let onclick = {
        let url = url.clone();
        let response = response.clone();
        let shortened_url = shortened_url.clone();
        let qr_code = qr_code.clone();

        Callback::from(move |_| {
            let url_value = (*url).clone();
            let response = response.clone();
            let shortened_url = shortened_url.clone();
            let qr_code = qr_code.clone();

            wasm_bindgen_futures::spawn_local(async move {
                let body = serde_json::json!({ "url": url_value });

                match Request::post("/api/submit_url")
                    .header("Content-Type", "application/json")
                    .json(&body)
                    .unwrap()
                    .send()
                    .await
                {
                    Ok(resp) => {
                        let text = resp.text().await.unwrap_or("No response".to_string());
                        response.set(format!("Server replied: {}", text));
                        shortened_url.set(Some(text.clone())); // Store shortened URL

                        // Fetch QR code
                        match Request::get(&format!("/api/qr?url={}", text))
                            .send()
                            .await
                        {
                            Ok(qr_resp) => {
                                let qr_bytes = qr_resp.binary().await.unwrap_or_default();
                                let base64_qr = general_purpose::STANDARD.encode(&qr_bytes);
                                let data_uri = format!("data:image/png;base64,{}", base64_qr);
                                qr_code.set(Some(data_uri));
                            }
                            Err(err) => {
                                response.set(format!("QR Code Error: {:?}", err));
                                qr_code.set(None);
                            }
                        }
                    }
                    Err(err) => {
                        response.set(format!("Error: {:?}", err));
                        shortened_url.set(None);
                        qr_code.set(None);
                    }
                }
            });
        })
    };

    html! {
        <div style="padding: 1rem; font-family: sans-serif;">
            <h1>{ "Submit URL to Backend" }</h1>

            <input
                type="text"
                value={(*url).clone()}
                oninput={oninput}
                placeholder="Enter your URL here"
                style="width: 300px; padding: 0.5rem; margin-right: 1rem;"
            />

            <button onclick={onclick} style="padding: 0.5rem 1rem; cursor: pointer;">
                { "Submit" }
            </button>

            <div style="margin-top: 1rem;">
                if let Some(link) = &*shortened_url {
                    <div style="display: flex; align-items: center; gap: 1rem;">
                        <a
                            href={link.clone()}
                            target="_blank"
                            rel="noopener noreferrer"
                            style="color: blue; text-decoration: underline; cursor: pointer;"
                        >
                            { link }
                        </a>

                    </div>
                    if let Some(qr) = &*qr_code {
                        <div style="margin-top: 1rem;">
                            <h3>{ "QR Code" }</h3>
                            <img src={qr.clone()} alt="QR Code" style="width: 150px; height: 150px;"/>
                        </div>
                    }
                } else {
                    <p>{ (*response).clone() }</p>
                }
            </div>
        </div>
    }
}

fn main() {
    yew::Renderer::<App>::new().render();
}
