use anyhow::Result;
use base64::{engine::general_purpose::STANDARD as base64, Engine};
use reqwest::Url;
use serde_json::{json, Value};

use crate::types::{Attachment, Recipient};

use super::AzureCommunicationService;

const API_VERSION: &str = "2023-03-31";

fn mail_body(
    sender_address: &str,
    subject: &str,
    plain_text_body: Option<&str>,
    html_body: Option<&str>,
    recipients: &[Recipient],
    copies: &[Recipient],
    attachments: &[Attachment],
) -> Value {
    let list = |recipients: &[Recipient]| {
        recipients
            .iter()
            .map(|r| {
                json!({
                    "address": r.address,
                    "displayName": r.display_name,
                })
            })
            .collect::<Vec<_>>()
    };
    let mut body = json!({
        "senderAddress": sender_address,
        "recipients": {
            "to": list(recipients),
        },
        "content": {
            "subject": subject,
            "plainText": plain_text_body,
            "html": html_body,
        }
    });
    if !copies.is_empty() {
        body["recipients"]["cc"] = list(copies).into();
    }
    if !attachments.is_empty() {
        body["attachments"] = attachments
            .iter()
            .map(|a| {
                json!({
                    "name": a.name,
                    "contentType": a.content_type,
                    "contentInBase64": base64.encode(&a.content),
                })
            })
            .collect();
    }
    body
}

impl AzureCommunicationService {
    pub async fn send_mail(
        &self,
        sender_address: &str,
        subject: &str,
        plain_text_body: Option<&str>,
        html_body: Option<&str>,
        recipients: Vec<Recipient>,
    ) -> Result<()> {
        self.send_mail_attached(
            sender_address,
            subject,
            plain_text_body,
            html_body,
            recipients,
            Vec::new(),
            Vec::new(),
        )
        .await
    }

    pub async fn send_mail_attached(
        &self,
        sender_address: &str,
        subject: &str,
        plain_text_body: Option<&str>,
        html_body: Option<&str>,
        recipients: Vec<Recipient>,
        copies: Vec<Recipient>,
        attachments: Vec<Attachment>,
    ) -> Result<()> {
        let endpoint = &self.endpoint;

        let url = Url::parse(&format!(
            "{}emails:send?api-version={}",
            endpoint, API_VERSION
        ))?;

        let body = mail_body(
            sender_address,
            subject,
            plain_text_body,
            html_body,
            &recipients,
            &copies,
            &attachments,
        )
        .to_string();

        let request = self.create_az_request(url, body)?;

        match request.send().await {
            Ok(response) => match response.status().as_u16() {
                200..=299 => Ok(()),
                _ => {
                    let body = response.text().await?;
                    Err(anyhow::anyhow!("Error sending email: {}", body))
                }
            },
            Err(e) => Err(anyhow::Error::from(e)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn recipients() -> Vec<Recipient> {
        vec![Recipient::new("to@example.com", Some("To"))]
    }

    #[test]
    fn body_without_attachments_has_no_field() {
        let body = mail_body("from@example.com", "Subject", Some("text"), None, &recipients(), &[], &[]);
        assert!(body.get("attachments").is_none());
        assert!(body["recipients"].get("cc").is_none());
        assert_eq!(body["recipients"]["to"][0]["address"], "to@example.com");
    }

    #[test]
    fn body_with_copies_has_cc_field() {
        let copies = vec![Recipient::new("cc@example.com", Some("Cc"))];
        let body = mail_body("from@example.com", "Subject", Some("text"), None, &recipients(), &copies, &[]);
        assert_eq!(body["recipients"]["cc"][0]["address"], "cc@example.com");
        assert_eq!(body["recipients"]["cc"][0]["displayName"], "Cc");
        assert_eq!(body["recipients"]["to"][0]["address"], "to@example.com");
    }

    #[test]
    fn body_with_attachment_has_base64_content() {
        let attachment = Attachment::new("a.pdf", "application/pdf", b"%PDF".to_vec());
        let body = mail_body("from@example.com", "Subject", None, Some("<p>x</p>"), &recipients(), &[], &[attachment]);
        assert_eq!(body["attachments"][0]["name"], "a.pdf");
        assert_eq!(body["attachments"][0]["contentType"], "application/pdf");
        assert_eq!(body["attachments"][0]["contentInBase64"], "JVBERg==");
    }
}
