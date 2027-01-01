use std::sync::Arc;

use application::{
    follow_up::{CaseView, FollowUp, FollowUpError, Message, ReporterCases},
    ports::{Clock, ReceiptCodes},
};
use axum::{
    Json,
    extract::{State, rejection::JsonRejection},
    http::StatusCode,
};
use chrono::NaiveDate;
use domain::{
    deadlines::{self, CaseDeadlines},
    message::{self, Author, InvalidMessage, MessageText},
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::problem::Problem;

// The requests have no `Debug`, because a receipt code gives access to a case.

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ViewCaseRequest {
    /// Case, spaces and hyphens do not matter.
    receipt_code: String,
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SendMessageRequest {
    receipt_code: String,
    #[schema(min_length = 1, max_length = 5_000)]
    text: String,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum MessageAuthor {
    Reporter,
    CaseHandler,
}

#[derive(Clone, Copy, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum MessageKind {
    Message,
    Acknowledgement,
    Feedback,
}

impl From<message::MessageKind> for MessageKind {
    fn from(kind: message::MessageKind) -> Self {
        match kind {
            message::MessageKind::Message => Self::Message,
            message::MessageKind::Acknowledgement => Self::Acknowledgement,
            message::MessageKind::Feedback => Self::Feedback,
        }
    }
}

impl From<MessageKind> for message::MessageKind {
    fn from(kind: MessageKind) -> Self {
        match kind {
            MessageKind::Message => Self::Message,
            MessageKind::Acknowledgement => Self::Acknowledgement,
            MessageKind::Feedback => Self::Feedback,
        }
    }
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum DeadlineStatus {
    Open,
    Met,
    MetLate,
    Overdue,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Deadline {
    /// Last day.
    due: NaiveDate,
    /// The day it was done. Missing when it has not been done.
    #[serde(skip_serializing_if = "Option::is_none")]
    done_on: Option<NaiveDate>,
    status: DeadlineStatus,
}

impl From<deadlines::Deadline> for Deadline {
    fn from(deadline: deadlines::Deadline) -> Self {
        Self {
            due: deadline.due,
            done_on: deadline.done_on,
            status: match deadline.status {
                deadlines::DeadlineStatus::Open => DeadlineStatus::Open,
                deadlines::DeadlineStatus::Met => DeadlineStatus::Met,
                deadlines::DeadlineStatus::MetLate => DeadlineStatus::MetLate,
                deadlines::DeadlineStatus::Overdue => DeadlineStatus::Overdue,
            },
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct Deadlines {
    acknowledgement: Deadline,
    feedback: Deadline,
}

impl From<CaseDeadlines> for Deadlines {
    fn from(deadlines: CaseDeadlines) -> Self {
        Self {
            acknowledgement: deadlines.acknowledgement.into(),
            feedback: deadlines.feedback.into(),
        }
    }
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CaseMessage {
    author: MessageAuthor,
    kind: MessageKind,
    sent_on: NaiveDate,
    text: String,
}

/// Does not include the report itself.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ReporterCase {
    received_on: NaiveDate,
    deadlines: Deadlines,
    /// Oldest first.
    messages: Vec<CaseMessage>,
}

impl From<Message> for CaseMessage {
    fn from(message: Message) -> Self {
        Self {
            author: match message.author {
                Author::Reporter => MessageAuthor::Reporter,
                Author::CaseHandler => MessageAuthor::CaseHandler,
            },
            kind: message.kind.into(),
            sent_on: message.sent_on,
            text: message.text.as_str().to_owned(),
        }
    }
}

impl From<CaseView> for ReporterCase {
    fn from(case: CaseView) -> Self {
        Self {
            received_on: case.received_on,
            deadlines: case.deadlines.into(),
            messages: case.messages.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<FollowUpError> for Problem {
    fn from(error: FollowUpError) -> Self {
        match error {
            FollowUpError::CaseNotFound => Self::case_not_found(),
            FollowUpError::CaseFull => Self::case_full(),
            FollowUpError::Port(error) => {
                tracing::error!(%error, "a case could not be read or changed");
                Self::service_unavailable()
            }
        }
    }
}

/// Show a case to the reporter. The code is sent in the body, because addresses end up in logs and browser history.
#[utoipa::path(
    post,
    path = "/api/follow-up",
    operation_id = "viewCase",
    tag = "reports",
    request_body = ViewCaseRequest,
    responses(
        (status = 200, body = ReporterCase),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 503, body = Problem, content_type = "application/problem+json")
    )
)]
pub async fn view<S, R, C>(
    State(follow_up): State<Arc<FollowUp<S, R, C>>>,
    request: Result<Json<ViewCaseRequest>, JsonRejection>,
) -> Result<Json<ReporterCase>, Problem>
where
    S: ReporterCases + 'static,
    R: ReceiptCodes + 'static,
    C: Clock + 'static,
{
    let Json(request) = request?;
    let case = follow_up.view(&request.receipt_code).await?;
    Ok(Json(case.into()))
}

/// Send a message to the case handlers.
#[utoipa::path(
    post,
    path = "/api/follow-up/messages",
    operation_id = "sendMessage",
    tag = "reports",
    request_body = SendMessageRequest,
    responses(
        (status = 204),
        (status = 400, body = Problem, content_type = "application/problem+json"),
        (status = 404, body = Problem, content_type = "application/problem+json"),
        (status = 409, body = Problem, content_type = "application/problem+json"),
        (status = 413, body = Problem, content_type = "application/problem+json"),
        (status = 422, body = Problem, content_type = "application/problem+json"),
        (status = 503, body = Problem, content_type = "application/problem+json")
    )
)]
pub async fn send_message<S, R, C>(
    State(follow_up): State<Arc<FollowUp<S, R, C>>>,
    request: Result<Json<SendMessageRequest>, JsonRejection>,
) -> Result<StatusCode, Problem>
where
    S: ReporterCases + 'static,
    R: ReceiptCodes + 'static,
    C: Clock + 'static,
{
    let Json(request) = request?;
    let text = MessageText::new(&request.text).map_err(|error| match error {
        InvalidMessage::Empty => Problem::message_empty(),
        InvalidMessage::TooLong => Problem::message_too_long(),
    })?;
    follow_up.send(&request.receipt_code, text).await?;
    Ok(StatusCode::NO_CONTENT)
}
