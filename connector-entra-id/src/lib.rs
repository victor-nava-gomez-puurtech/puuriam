use extism_pdk::*;
use serde::{Deserialize, Serialize};
use anyhow::anyhow;

#[derive(Serialize, Deserialize)]
struct UserInput {
    username: String,
    first_name: String,
    last_name: String,
    email: String,
}

#[derive(Serialize, Deserialize)]
struct EntraIdPayload {
    accountEnabled: bool,
    displayName: String,
    mailNickname: String,
    passwordProfile: PasswordProfile,
    userPrincipalName: String,
}

#[derive(Serialize, Deserialize)]
struct PasswordProfile {
    forceChangePasswordNextSignIn: bool,
    password: String,
}



#[derive(Serialize, Deserialize)]
struct User {
    username: String, // Maps to userPrincipalName
    #[serde(rename = "firstName")]
    first_name: String,
    #[serde(rename = "lastName")]
    last_name: String,
    email: String,
}

// Estructura simplificada para el payload de Microsoft Graph
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct GraphUser {
    account_enabled: bool,
    display_name: String,
    mail_nickname: String,
    user_principal_name: String,
    password_profile: PasswordProfile,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PasswordProfile {
    force_change_password_next_sign_in: bool,
    password: String,
}

#[derive(Deserialize)]
struct GraphResponse {
    id: String,
}

#[plugin_fn]
pub fn provision_user(input: String) -> FnResult<String> {

    let api_token = config.get("api_token")
        .ok_or_else(|| WithReturnCode::new(anyhow!("Missing api_token in config"), 5))?
        .to_string();

    let tenant_id = config.get("tenant_id")
        .ok_or_else(|| WithReturnCode::new(anyhow!("Missing tenant_id in config"), 6))?
        .to_string();

    // 1. Parsear el input JSON
    let user: User = serde_json::from_str(&input)
        .map_err(|e| WithReturnCode::new(e.into(), 1))?;

    // 2. Transformar datos para Microsoft Graph
    // Nota: En un caso real, la contraseña sería generada o pasada seguramente.
    // El mailNickname suele ser la parte local del correo o username.
    let mail_nickname = user.username.split('@').next().unwrap_or("user").to_string();
    
    let graph_payload = GraphUser {
        account_enabled: true,
        display_name: format!("{} {}", user.first_name, user.last_name),
        mail_nickname,
        user_principal_name: user.username.clone(),
        password_profile: PasswordProfile {
            force_change_password_next_sign_in: true,
            password: "ChangeThisPassword123!".to_string(), // Dummy password
        },
    };

    let request_body = serde_json::to_string(&graph_payload)
        .map_err(|e| WithReturnCode::new(e.into(), 2))?;

    // 3. Crear la request HTTP
    let req = HttpRequest::new("https://graph.microsoft.com/v1.0/users")
        .with_method("POST")
        .with_header("Content-Type", "application/json")
        .with_header("Authorization", format!("Bearer {}", api_token))
        .with_body(serde_json::to_string(&graph_payload)?); 
        
    // 4. Ejecutar la request
    let res = http::request(&req, Some(request_body))
        .map_err(|e| WithReturnCode::new(e.into(), 3))?;

    // Verificar status code
    if res.status_code() >= 200 && res.status_code() < 300 {
        let body = res.body();
        let body_str = String::from_utf8(body).unwrap_or_default();
        
        // Intentar parsear el ID de la respuesta
        // Graph devuelve el objeto creado completo.
        if let Ok(graph_res) = serde_json::from_str::<GraphResponse>(&body_str) {
             let output = serde_json::json!({
                "status": "success",
                "providerId": graph_res.id,
                "platform": "Entra ID"
            });
            return Ok(output.to_string());
        }
        
        // Fallback si no se puede parsear
         let output = serde_json::json!({
                "status": "success",
                "rawResponse": body_str
            });
         Ok(output.to_string())
    } else {
        let body = String::from_utf8(res.body()).unwrap_or_default();
        let error_msg = format!("Error from Entra ID: {} - Body: {}", res.status_code(), body);
        Err(WithReturnCode::new(anyhow::anyhow!(error_msg), 4))
    }
}
