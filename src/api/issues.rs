//! Issues Rest API Endpoint definitions
//! [Redmine Documentation](https://www.redmine.org/projects/redmine/wiki/Rest_Issues)
//!
//! [Redmine Documentation Journals](https://www.redmine.org/projects/redmine/wiki/Rest_IssueJournals)
//! (Journals in Redmine terminology are notes/comments and change histories for an issue)
//!
//! - [ ] all issues endpoint
//!   - [x] sort
//!     - [ ] limit sort to the existing columns only instead of a string value
//!   - [x] query_id parameter
//!   - [x] pagination
//!   - [x] issue_id filter
//!     - [x] issue id (multiple are possible, comma separated)
//!   - [x] project_id filter
//!     - [x] project id (multiple are possible, comma separated)
//!   - [x] subproject_id filter
//!     - [x] !* filter to only get parent project issues
//!   - [x] tracker_id filter
//!     - [x] tracker id (multiple are possible, comma separated)
//!   - [x] status_id filter
//!     - [x] open (default)
//!     - [x] closed
//!     - [x] for both
//!     - [x] status id (multiple are possible, comma separated)
//!   - [x] category_id filter
//!     - [x] category id (multiple are possible, comma separated)
//!   - [x] priority_id filter
//!     - [x] priority id (multiple are possible, comma separated)
//!   - [x] author_id filter
//!     - [x] any
//!     - [x] me
//!     - [x] !me
//!     - [x] user/group id (multiple are possible, comma separated)
//!     - [x] negation of list
//!   - [x] assigned_to_id filter
//!     - [x] any
//!     - [x] me
//!     - [x] !me
//!     - [x] user/group id (multiple are possible, comma separated)
//!     - [x] negation of list
//!     - [x] none (!*)
//!   - [x] fixed_version_id filter (Target version, API uses old name)
//!     - [x] version id (multiple are possible, comma separated)
//!   - [x] is_private filter
//!   - [x] parent_id filter
//!     - [x] issue id (multiple are possible, comma separated)
//!   - [x] custom field filter
//!     - [x] exact match
//!     - [ ] substring match
//!     - [ ] what about multiple value custom fields?
//!   - [x] subject filter
//!     - [x] exact match
//!     - [x] substring match
//!   - [x] description filter
//!     - [x] exact match
//!     - [x] substring match
//!   - [x] done_ratio filter
//!     - [x] exact match
//!     - [x] less than, greater than ?
//!     - [x] range?
//!   - [x] estimated_hours filter
//!     - [x] exact match
//!     - [x] less than, greater than ?
//!     - [x] range?
//!   - [x] created_on filter
//!     - [x] exact match
//!     - [x] less than, greater than
//!     - [x] date range
//!   - [x] updated_on filter
//!     - [x] exact match
//!     - [x] less than, greater than
//!     - [x] date range
//!   - [x] start_date filter
//!     - [x] exact match
//!     - [x] less than, greater than
//!     - [x] date range
//!   - [x] due_date filter
//!     - [x] exact match
//!     - [x] less than, greater than
//!     - [x] date range
//! - [x] specific issue endpoint
//! - [x] create issue endpoint
//!   - [ ] attachments
//! - [x] update issue endpoint
//!   - [ ] attachments
//! - [x] delete issue endpoint
//! - [x] add watcher endpoint
//! - [x] remove watcher endpoint
//! - [ ] fields for issue changesets
//!
use derive_builder::Builder;
use reqwest::Method;
use std::borrow::Cow;

use crate::api::attachments::Attachment;
use crate::api::custom_fields::{CustomField, CustomFieldEssentialsWithValue};
use crate::api::enumerations::IssuePriorityEssentials;
use crate::api::groups::{Group, GroupEssentials};
use crate::api::issue_categories::IssueCategoryEssentials;
use crate::api::issue_relations::IssueRelation;
use crate::api::issue_statuses::IssueStatusEssentials;
use crate::api::projects::ProjectEssentials;
use crate::api::projects::ProjectStatusFilter;
use crate::api::trackers::TrackerEssentials;
use crate::api::users::UserEssentials;
use crate::api::versions::VersionEssentials;
use crate::api::{
    CustomFieldFilter, DateFilter, DateTimeFilterPast, Endpoint, FloatFilter, IntegerFilter,
    NoPagination, Pageable, QueryParams, ReturnsJsonResponse, StringFieldFilter,
};
use serde::Serialize;

/// a minimal type for Redmine users or groups used in lists of assignees included in
/// other Redmine objects
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct AssigneeEssentials {
    /// numeric id
    pub id: u64,
    /// display name
    pub name: String,
}

impl From<UserEssentials> for AssigneeEssentials {
    fn from(v: UserEssentials) -> Self {
        Self {
            id: v.id,
            name: v.name,
        }
    }
}

impl From<&UserEssentials> for AssigneeEssentials {
    fn from(v: &UserEssentials) -> Self {
        Self {
            id: v.id,
            name: v.name.to_owned(),
        }
    }
}

impl From<GroupEssentials> for AssigneeEssentials {
    fn from(v: GroupEssentials) -> Self {
        Self {
            id: v.id,
            name: v.name,
        }
    }
}

impl From<&GroupEssentials> for AssigneeEssentials {
    fn from(v: &GroupEssentials) -> Self {
        Self {
            id: v.id,
            name: v.name.to_owned(),
        }
    }
}

impl From<Group> for AssigneeEssentials {
    fn from(v: Group) -> Self {
        Self {
            id: v.id,
            name: v.name,
        }
    }
}

impl From<&Group> for AssigneeEssentials {
    fn from(v: &Group) -> Self {
        Self {
            id: v.id,
            name: v.name.to_owned(),
        }
    }
}

/// a minimal type for Redmine issues included in
/// other Redmine objects
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct IssueEssentials {
    /// numeric id
    pub id: u64,
}

impl From<Issue> for IssueEssentials {
    fn from(v: Issue) -> Self {
        Self { id: v.id }
    }
}

impl From<&Issue> for IssueEssentials {
    fn from(v: &Issue) -> Self {
        Self { id: v.id }
    }
}

/// the minimal data about a code repository included in other
/// redmine objects
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct RepositoryEssentials {
    /// numeric id
    pub id: u64,
    /// the textual identifier
    pub identifier: String,
}

/// the type of issue changesets
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct IssueChangeset {
    /// the revision of the changeset (e.g. commit id or number depending on VCS)
    revision: String,
    /// the committer
    user: UserEssentials,
    /// the commit message
    comments: String,
    /// the timestamp when this was committed
    #[serde(
        serialize_with = "crate::api::serialize_rfc3339",
        deserialize_with = "crate::api::deserialize_rfc3339"
    )]
    committed_on: time::OffsetDateTime,
}

/// the type of journal change
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum ChangePropertyType {
    /// issue attribute change
    #[serde(rename = "attr")]
    Attr,
    /// Custom field change
    #[serde(rename = "cf")]
    Cf,
    /// change in issue relations
    #[serde(rename = "relation")]
    Relation,
    /// change in attachments
    #[serde(rename = "attachment")]
    Attachment,
}

/// a changed attribute entry in a journal entry
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct JournalChange {
    /// name of the attribute
    pub name: String,
    /// old value
    pub old_value: Option<String>,
    /// new value
    pub new_value: Option<String>,
    /// what kind of property we are dealing with
    pub property: ChangePropertyType,
}

/// journals (issue comments and changes)
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Journal {
    /// numeric id
    pub id: u64,
    /// the author of the journal entry
    pub user: UserEssentials,
    /// the comment content
    pub notes: Option<String>,
    /// is this a private comment
    pub private_notes: bool,
    /// The time when this comment/change was created
    #[serde(
        serialize_with = "crate::api::serialize_rfc3339",
        deserialize_with = "crate::api::deserialize_rfc3339"
    )]
    pub created_on: time::OffsetDateTime,
    /// The time when this comment/change was last updated
    #[serde(
        serialize_with = "crate::api::serialize_rfc3339",
        deserialize_with = "crate::api::deserialize_rfc3339"
    )]
    pub updated_on: time::OffsetDateTime,
    /// The user who updated the comment/change if it differs from the author
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_by: Option<UserEssentials>,
    /// changed issue attributes
    pub details: Vec<JournalChange>,
}

/// minimal issue used e.g. in child issues
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ChildIssue {
    /// numeric id
    pub id: u64,
    /// subject
    pub subject: String,
    /// tracker
    pub tracker: TrackerEssentials,
    /// children
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub children: Option<Vec<Self>>,
}

/// a type for issue to use as an API return type
///
/// alternatively you can use your own type limited to the fields you need
#[derive(Debug, Clone, Serialize, serde::Deserialize)]
pub struct Issue {
    /// numeric id
    pub id: u64,
    /// parent issue
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent: Option<IssueEssentials>,
    /// the project of the issue
    pub project: ProjectEssentials,
    /// the tracker of the issue
    pub tracker: TrackerEssentials,
    /// the issue status
    pub status: IssueStatusEssentials,
    /// the issue priority
    pub priority: IssuePriorityEssentials,
    /// the issue author
    pub author: UserEssentials,
    /// the user or group the issue is assigned to
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assigned_to: Option<AssigneeEssentials>,
    /// the issue category
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<IssueCategoryEssentials>,
    /// the version the issue is assigned to
    #[serde(rename = "fixed_version", skip_serializing_if = "Option::is_none")]
    pub version: Option<VersionEssentials>,
    /// the issue subject
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// the issue description
    pub description: Option<String>,
    /// is the issue private (only visible to roles that have the relevant permission enabled)
    pub is_private: Option<bool>,
    /// the start date for the issue
    pub start_date: Option<time::Date>,
    /// the due date for the issue
    pub due_date: Option<time::Date>,
    /// the time when the issue was closed
    #[serde(
        serialize_with = "crate::api::serialize_optional_rfc3339",
        deserialize_with = "crate::api::deserialize_optional_rfc3339"
    )]
    pub closed_on: Option<time::OffsetDateTime>,
    /// the percentage done
    pub done_ratio: u64,
    /// custom fields with values
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_fields: Option<Vec<CustomFieldEssentialsWithValue>>,
    /// estimated hours it will take to implement this issue
    pub estimated_hours: Option<f64>,
    /// The time when this issue was created
    #[serde(
        serialize_with = "crate::api::serialize_rfc3339",
        deserialize_with = "crate::api::deserialize_rfc3339"
    )]
    pub created_on: time::OffsetDateTime,
    /// The time when this issue was last updated
    #[serde(
        serialize_with = "crate::api::serialize_rfc3339",
        deserialize_with = "crate::api::deserialize_rfc3339"
    )]
    pub updated_on: time::OffsetDateTime,
    /// issue attachments (only when include parameter is used)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attachments: Option<Vec<Attachment>>,
    /// issue relations (only when include parameter is used)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relations: Option<Vec<IssueRelation>>,
    /// issue changesets (only when include parameter is used)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub changesets: Option<Vec<IssueChangeset>>,
    /// journal entries (comments and changes), only when include parameter is used
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub journals: Option<Vec<Journal>>,
    /// child issues (only when include parameter is used)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub children: Option<Vec<ChildIssue>>,
    /// watchers
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub watchers: Option<Vec<UserEssentials>>,
    /// the statuses the current user can set on this issue (only when
    /// [IssueInclude::AllowedStatuses] is used, needs Redmine 5.0 or later)
    ///
    /// This is an empty list, not None, if the workflow has no transitions
    /// for the issue.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allowed_statuses: Option<Vec<IssueStatusEssentials>>,
    /// the hours spent
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spent_hours: Option<f64>,
    /// the total hours spent on this and sub-tasks
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_spent_hours: Option<f64>,
    /// the total hours estimated on this and sub-tasks
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_estimated_hours: Option<f64>,
}

/// ways to filter for subproject
#[derive(Debug, Clone)]
pub enum SubProjectFilter {
    /// return no issues from subjects
    OnlyParentProject,
    /// return issues from a specific list of sub project ids
    TheseSubProjects(Vec<u64>),
    /// return issues from any but a specific list of sub project ids
    NotTheseSubProjects(Vec<u64>),
}

impl std::fmt::Display for SubProjectFilter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::OnlyParentProject => {
                write!(f, "!*")
            }
            Self::TheseSubProjects(ids) => {
                let s: String = ids
                    .iter()
                    .map(|e| e.to_string())
                    .collect::<Vec<_>>()
                    .join(",");
                write!(f, "{s}")
            }
            Self::NotTheseSubProjects(ids) => {
                let s: String = ids
                    .iter()
                    .map(|e| format!("!{e}"))
                    .collect::<Vec<_>>()
                    .join(",");
                write!(f, "{s}")
            }
        }
    }
}

/// ways to filter for issue status
#[derive(Debug, Clone)]
pub enum IssueStatusFilter {
    /// match all open statuses (default if no status filter is specified
    Open,
    /// match all closed statuses
    Closed,
    /// match both open and closed statuses
    All,
    /// match a specific list of statuses
    TheseStatuses(Vec<u64>),
    /// match any status but a specific list of statuses
    NotTheseStatuses(Vec<u64>),
}

impl std::fmt::Display for IssueStatusFilter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Open => {
                write!(f, "open")
            }
            Self::Closed => {
                write!(f, "closed")
            }
            Self::All => {
                write!(f, "*")
            }
            Self::TheseStatuses(ids) => {
                let s: String = ids
                    .iter()
                    .map(|e| e.to_string())
                    .collect::<Vec<_>>()
                    .join(",");
                write!(f, "{s}")
            }
            Self::NotTheseStatuses(ids) => {
                let s: String = ids
                    .iter()
                    .map(|e| format!("!{e}"))
                    .collect::<Vec<_>>()
                    .join(",");
                write!(f, "{s}")
            }
        }
    }
}

/// ways to filter for users in author (always a user (not group), never !*)
#[derive(Debug, Clone)]
pub enum UserFilter {
    /// match any user
    AnyUser,
    /// match the current API user
    Me,
    /// match any user but the current API user
    NotMe,
    /// match a specific list of users
    TheseUsers(Vec<u64>),
    /// match a negated specific list of users
    NotTheseUsers(Vec<u64>),
}

impl std::fmt::Display for UserFilter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AnyUser => {
                write!(f, "*")
            }
            Self::Me => {
                write!(f, "me")
            }
            Self::NotMe => {
                write!(f, "!me")
            }
            Self::TheseUsers(ids) => {
                let s: String = ids
                    .iter()
                    .map(|e| e.to_string())
                    .collect::<Vec<_>>()
                    .join(",");
                write!(f, "{s}")
            }
            Self::NotTheseUsers(ids) => {
                let s: String = ids
                    .iter()
                    .map(|e| format!("!{e}"))
                    .collect::<Vec<_>>()
                    .join(",");
                write!(f, "{s}")
            }
        }
    }
}

/// ways to filter for roles
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum RoleFilter {
    /// match any role
    AnyRole,
    /// match a specific list of role ids
    TheseRoles(Vec<u64>),
    /// match any role but a specific list of role ids
    NotTheseRoles(Vec<u64>),
}

impl std::fmt::Display for RoleFilter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AnyRole => {
                write!(f, "*")
            }
            Self::TheseRoles(ids) => {
                let s: String = ids
                    .iter()
                    .map(|e| e.to_string())
                    .collect::<Vec<_>>()
                    .join(",");
                write!(f, "{s}")
            }
            Self::NotTheseRoles(ids) => {
                let s: String = ids
                    .iter()
                    .map(|e| format!("!{e}"))
                    .collect::<Vec<_>>()
                    .join(",");
                write!(f, "{s}")
            }
        }
    }
}

/// ways to filter for groups the assignee is a member of
#[derive(Debug, Clone)]
pub enum MemberOfGroupFilter {
    /// match any group
    AnyGroup,
    /// match a specific list of group ids
    TheseGroups(Vec<u64>),
    /// match any group but a specific list of group ids
    NotTheseGroups(Vec<u64>),
}

impl std::fmt::Display for MemberOfGroupFilter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AnyGroup => {
                write!(f, "*")
            }
            Self::TheseGroups(ids) => {
                let s: String = ids
                    .iter()
                    .map(|e| e.to_string())
                    .collect::<Vec<_>>()
                    .join(",");
                write!(f, "{s}")
            }
            Self::NotTheseGroups(ids) => {
                let s: String = ids
                    .iter()
                    .map(|e| format!("!{e}"))
                    .collect::<Vec<_>>()
                    .join(",");
                write!(f, "{s}")
            }
        }
    }
}

/// ways to filter for users or groups in assignee
#[derive(Debug, Clone)]
pub enum FixedVersionStatusFilter {
    /// match open versions
    Open,
    /// match locked versions
    Locked,
    /// match closed versions
    Closed,
}

impl std::fmt::Display for FixedVersionStatusFilter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Open => {
                write!(f, "open")
            }
            Self::Locked => {
                write!(f, "locked")
            }
            Self::Closed => {
                write!(f, "closed")
            }
        }
    }
}

/// ways to filter for users or groups in assignee
#[derive(Debug, Clone)]
pub enum AssigneeFilter {
    /// match any user or group
    AnyAssignee,
    /// match the current API user
    Me,
    /// match any assignee but the current API user
    NotMe,
    /// match a specific list of users or groups
    TheseAssignees(Vec<u64>),
    /// match a negated specific list of users or groups
    NotTheseAssignees(Vec<u64>),
    /// match unassigned
    NoAssignee,
}

impl std::fmt::Display for AssigneeFilter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AnyAssignee => {
                write!(f, "*")
            }
            Self::Me => {
                write!(f, "me")
            }
            Self::NotMe => {
                write!(f, "!me")
            }
            Self::TheseAssignees(ids) => {
                let s: String = ids
                    .iter()
                    .map(|e| e.to_string())
                    .collect::<Vec<_>>()
                    .join(",");
                write!(f, "{s}")
            }
            Self::NotTheseAssignees(ids) => {
                let s: String = ids
                    .iter()
                    .map(|e| format!("!{e}"))
                    .collect::<Vec<_>>()
                    .join(",");
                write!(f, "{s}")
            }
            Self::NoAssignee => {
                write!(f, "!*")
            }
        }
    }
}

/// Filter for a custom field, consisting of its ID and a StringFieldFilter for its value.
#[derive(Debug, Clone)]
pub enum SortByColumn {
    /// Sort in an ascending direction
    Forward {
        /// the column to sort by
        column_name: String,
    },
    /// Sort in a descending direction
    Reverse {
        /// the column to sort by
        column_name: String,
    },
}

impl std::fmt::Display for SortByColumn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Forward { column_name } => {
                write!(f, "{column_name}")
            }
            Self::Reverse { column_name } => {
                write!(f, "{column_name}:desc")
            }
        }
    }
}

/// The types of associated data which can be fetched along with a issue
#[derive(Debug, Clone)]
pub enum IssueListInclude {
    /// Issue relations
    Relations,
    /// Issue time entries
    TimeEntries,
}

impl std::fmt::Display for IssueListInclude {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Relations => {
                write!(f, "relations")
            }
            Self::TimeEntries => {
                write!(f, "time_entries")
            }
        }
    }
}

/// The endpoint for all Redmine issues
#[derive(Debug, Clone, Builder)]
#[builder(setter(strip_option))]
pub struct ListIssues {
    /// Include associated data
    #[builder(default)]
    include: Option<Vec<IssueListInclude>>,
    /// Sort by column
    #[builder(default)]
    sort: Option<Vec<SortByColumn>>,
    /// Filter by issue id(s)
    #[builder(default)]
    issue_id: Option<Vec<u64>>,
    /// Filter by project id
    #[builder(default)]
    project_id: Option<Vec<u64>>,
    /// Filter by subproject
    #[builder(default)]
    subproject_id: Option<SubProjectFilter>,
    /// Filter by tracker id
    #[builder(default)]
    tracker_id: Option<Vec<u64>>,
    /// Filter by priority id
    #[builder(default)]
    priority_id: Option<Vec<u64>>,
    /// Filter by parent issue id
    #[builder(default)]
    parent_id: Option<Vec<u64>>,
    /// Filter by issue category id
    #[builder(default)]
    category_id: Option<Vec<u64>>,
    /// Filter by issue status
    #[builder(default)]
    status_id: Option<IssueStatusFilter>,
    /// Filter by subject
    #[builder(default)]
    subject: Option<StringFieldFilter>,
    /// Filter by description
    #[builder(default)]
    description: Option<StringFieldFilter>,
    /// Filter by notes (journal content)
    #[builder(default)]
    notes: Option<StringFieldFilter>,
    /// Filter by watcher id
    #[builder(default)]
    watcher_id: Option<Vec<u64>>,
    /// Filter by author
    #[builder(default)]
    author: Option<UserFilter>,
    /// Filter by updated_by
    #[builder(default)]
    updated_by: Option<UserFilter>,
    /// Filter by last_updated_by
    #[builder(default)]
    last_updated_by: Option<UserFilter>,
    /// Filter by attachment
    #[builder(default)]
    attachment: Option<bool>,
    /// Filter by attachment description
    #[builder(default)]
    attachment_description: Option<StringFieldFilter>,
    /// Filter by project status
    #[builder(default)]
    project_status: Option<ProjectStatusFilter>,
    /// Filter by any searchable field (free-text search)
    #[builder(default)]
    any_searchable: Option<StringFieldFilter>,
    /// Filter by custom fields
    #[builder(default)]
    custom_field_filters: Option<Vec<CustomFieldFilter>>,
    /// Filter by assignee
    #[builder(default)]
    assignee: Option<AssigneeFilter>,
    /// Filter by a saved query
    #[builder(default)]
    query_id: Option<u64>,
    /// Filter by target version
    #[builder(default)]
    version_id: Option<Vec<u64>>,
    /// Filter by creation time
    #[builder(default)]
    created_on: Option<DateTimeFilterPast>,
    /// Filter by update time
    #[builder(default)]
    updated_on: Option<DateTimeFilterPast>,
    /// Filter by start date
    #[builder(default)]
    start_date: Option<DateFilter>,
    /// Filter by due date
    #[builder(default)]
    due_date: Option<DateFilter>,
    /// Filter by spent time
    #[builder(default)]
    spent_time: Option<FloatFilter>,
    /// Filter by closed on date
    #[builder(default)]
    closed_on: Option<DateTimeFilterPast>,
    /// Filter by estimated hours
    #[builder(default)]
    estimated_hours: Option<FloatFilter>,
    /// Filter by done ratio
    #[builder(default)]
    done_ratio: Option<IntegerFilter>,
    /// Filter by author group
    #[builder(default)]
    author_group: Option<MemberOfGroupFilter>,
    /// Filter by author role
    #[builder(default)]
    author_role: Option<RoleFilter>,
    /// Filter by groups the assignee is a member of
    #[builder(default)]
    member_of_group: Option<MemberOfGroupFilter>,
    /// Filter by roles the assignee has
    #[builder(default)]
    assigned_to_role: Option<RoleFilter>,
    /// Filter by fixed version due date
    #[builder(default)]
    fixed_version_due_date: Option<DateFilter>,
    /// Filter by fixed version status
    #[builder(default)]
    fixed_version_status: Option<FixedVersionStatusFilter>,
    /// Filter by child issue id
    #[builder(default)]
    child_id: Option<Vec<u64>>,
    /// Filter by private status
    #[builder(default)]
    is_private: Option<bool>,
}

impl ReturnsJsonResponse for ListIssues {}

impl Pageable for ListIssues {
    fn response_wrapper_key(&self) -> String {
        "issues".to_string()
    }
}

impl ListIssues {
    /// Create a builder for the endpoint.
    #[must_use]
    pub fn builder() -> ListIssuesBuilder {
        ListIssuesBuilder::default()
    }
}

impl Endpoint for ListIssues {
    fn method(&self) -> Method {
        Method::GET
    }

    fn endpoint(&self) -> Cow<'static, str> {
        "issues.json".into()
    }

    fn parameters(&self) -> QueryParams<'_> {
        let mut params = QueryParams::default();
        params.push_opt("include", self.include.as_ref());
        params.push_opt("sort", self.sort.as_ref());
        params.push_opt("issue_id", self.issue_id.as_ref());
        params.push_opt("project_id", self.project_id.as_ref());
        params.push_opt(
            "subproject_id",
            self.subproject_id.as_ref().map(|s| s.to_string()),
        );
        params.push_opt("tracker_id", self.tracker_id.as_ref());
        params.push_opt("priority_id", self.priority_id.as_ref());
        params.push_opt("parent_id", self.parent_id.as_ref());
        params.push_opt("category_id", self.category_id.as_ref());
        params.push_opt("status_id", self.status_id.as_ref().map(|s| s.to_string()));
        params.push_opt("subject", self.subject.as_ref().map(|s| s.to_string()));
        params.push_opt(
            "description",
            self.description.as_ref().map(|s| s.to_string()),
        );
        params.push_opt("notes", self.notes.as_ref().map(|s| s.to_string()));
        params.push_opt("author_id", self.author.as_ref().map(|s| s.to_string()));
        params.push_opt(
            "updated_by_id",
            self.updated_by.as_ref().map(|s| s.to_string()),
        );
        params.push_opt(
            "last_updated_by_id",
            self.last_updated_by.as_ref().map(|s| s.to_string()),
        );
        params.push_opt("attachment", self.attachment);
        params.push_opt(
            "attachment_description",
            self.attachment_description.as_ref().map(|s| s.to_string()),
        );
        params.push_opt(
            "project_status",
            self.project_status.as_ref().map(|s| s.to_string()),
        );
        params.push_opt(
            "any_searchable",
            self.any_searchable.as_ref().map(|s| s.to_string()),
        );
        if let Some(filters) = self.custom_field_filters.as_ref() {
            for filter in filters {
                params.push(format!("cf_{}", filter.id), filter.value.to_string());
            }
        }
        params.push_opt(
            "assigned_to_id",
            self.assignee.as_ref().map(|s| s.to_string()),
        );
        params.push_opt("query_id", self.query_id);
        params.push_opt("fixed_version_id", self.version_id.as_ref());
        params.push_opt(
            "created_on",
            self.created_on.as_ref().map(|s| s.to_string()),
        );
        params.push_opt(
            "updated_on",
            self.updated_on.as_ref().map(|s| s.to_string()),
        );
        params.push_opt(
            "start_date",
            self.start_date.as_ref().map(|s| s.to_string()),
        );
        params.push_opt("due_date", self.due_date.as_ref().map(|s| s.to_string()));
        params.push_opt(
            "spent_time",
            self.spent_time.as_ref().map(|s| s.to_string()),
        );
        params.push_opt("closed_on", self.closed_on.as_ref().map(|s| s.to_string()));
        params.push_opt(
            "estimated_hours",
            self.estimated_hours.as_ref().map(|s| s.to_string()),
        );
        params.push_opt(
            "done_ratio",
            self.done_ratio.as_ref().map(|s| s.to_string()),
        );
        params.push_opt(
            "author.group",
            self.author_group.as_ref().map(|s| s.to_string()),
        );
        params.push_opt(
            "author.role",
            self.author_role.as_ref().map(|s| s.to_string()),
        );
        params.push_opt(
            "member_of_group",
            self.member_of_group.as_ref().map(|s| s.to_string()),
        );
        params.push_opt(
            "assigned_to_role",
            self.assigned_to_role.as_ref().map(|s| s.to_string()),
        );
        params.push_opt(
            "fixed_version.due_date",
            self.fixed_version_due_date.as_ref().map(|s| s.to_string()),
        );
        params.push_opt(
            "fixed_version.status",
            self.fixed_version_status.as_ref().map(|s| s.to_string()),
        );
        params.push_opt("child_id", self.child_id.as_ref());
        params.push_opt("is_private", self.is_private);
        params.push_opt(
            "watcher_id",
            self.watcher_id.as_ref().map(|ids| {
                ids.iter()
                    .map(std::string::ToString::to_string)
                    .collect::<Vec<String>>()
                    .join(",")
            }),
        );
        params
    }
}

/// The types of associated data which can be fetched along with a issue
#[derive(Debug, Clone)]
pub enum IssueInclude {
    /// Child issues
    Children,
    /// Issue attachments
    Attachments,
    /// Issue relations
    Relations,
    /// VCS changesets
    Changesets,
    /// the notes and changes to the issue
    Journals,
    /// Users watching the issue
    Watchers,
    /// The statuses this issue can transition to
    ///
    /// This can be influenced by
    ///
    /// - the defined workflow
    ///   - the issue's current tracker
    ///   - the issue's current status
    ///   - the member's role
    /// - the existence of any open subtask(s)
    /// - the existence of any open blocking issue(s)
    /// - the existence of a closed parent issue
    ///
    AllowedStatuses,
}

impl std::fmt::Display for IssueInclude {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Children => {
                write!(f, "children")
            }
            Self::Attachments => {
                write!(f, "attachments")
            }
            Self::Relations => {
                write!(f, "relations")
            }
            Self::Changesets => {
                write!(f, "changesets")
            }
            Self::Journals => {
                write!(f, "journals")
            }
            Self::Watchers => {
                write!(f, "watchers")
            }
            Self::AllowedStatuses => {
                write!(f, "allowed_statuses")
            }
        }
    }
}

/// The endpoint for a specific Redmine issue
#[derive(Debug, Clone, Builder)]
#[builder(setter(strip_option))]
pub struct GetIssue {
    /// id of the issue to retrieve
    id: u64,
    /// associated data to include
    #[builder(default)]
    include: Option<Vec<IssueInclude>>,
}

impl ReturnsJsonResponse for GetIssue {}
impl NoPagination for GetIssue {}

impl GetIssue {
    /// Create a builder for the endpoint.
    #[must_use]
    pub fn builder() -> GetIssueBuilder {
        GetIssueBuilder::default()
    }
}

impl Endpoint for GetIssue {
    fn method(&self) -> Method {
        Method::GET
    }

    fn endpoint(&self) -> Cow<'static, str> {
        format!("issues/{}.json", self.id).into()
    }

    fn parameters(&self) -> QueryParams<'_> {
        let mut params = QueryParams::default();
        params.push_opt("include", self.include.as_ref());
        params
    }
}

/// the information the uploader needs to supply for an attachment
/// in [CreateIssue] or [UpdateIssue]
#[derive(Debug, Clone, Serialize)]
pub struct UploadedAttachment<'a> {
    /// the upload token from [UploadFile|crate::api::uploads::UploadFile]
    pub token: Cow<'a, str>,
    /// the filename
    pub filename: Cow<'a, str>,
    /// a description for the file
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<Cow<'a, str>>,
    /// the MIME content type of the file
    pub content_type: Cow<'a, str>,
}

/// The endpoint to create a Redmine issue
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Builder, Serialize)]
#[builder(setter(strip_option))]
pub struct CreateIssue<'a> {
    /// project for the issue
    project_id: u64,
    /// tracker for the issue
    #[builder(default)]
    tracker_id: Option<u64>,
    /// status of the issue
    #[builder(default)]
    status_id: Option<u64>,
    /// issue priority
    #[builder(default)]
    priority_id: Option<u64>,
    /// issue subject
    #[builder(setter(into), default)]
    subject: Option<Cow<'a, str>>,
    /// issue description
    #[builder(setter(into), default)]
    description: Option<Cow<'a, str>>,
    /// issue category
    #[builder(default)]
    category_id: Option<u64>,
    /// ID of the Target Versions (previously called 'Fixed Version' and still referred to as such in the API)
    #[builder(default, setter(name = "version"))]
    fixed_version_id: Option<u64>,
    /// user/group id the issue will be assigned to
    #[builder(default)]
    assigned_to_id: Option<u64>,
    /// Id of the parent issue
    #[builder(default)]
    parent_issue_id: Option<u64>,
    /// custom field values
    #[builder(default)]
    custom_fields: Option<Vec<CustomField<'a>>>,
    /// user ids of watchers of the issue
    #[builder(default)]
    watcher_user_ids: Option<Vec<u64>>,
    /// is the issue private (only visible to roles that have the relevant permission enabled)
    #[builder(default)]
    is_private: Option<bool>,
    /// estimated hours it will take to implement this issue
    #[builder(default)]
    estimated_hours: Option<f64>,
    /// the start date for the issue
    #[builder(default)]
    start_date: Option<time::Date>,
    /// the due date for the issue
    #[builder(default)]
    due_date: Option<time::Date>,
    /// the percentage done (0-100)
    #[builder(default)]
    done_ratio: Option<u64>,
    /// attachments (files)
    #[builder(default)]
    uploads: Option<Vec<UploadedAttachment<'a>>>,
}

impl<'a> CreateIssue<'a> {
    /// Create a builder for the endpoint.
    #[must_use]
    pub fn builder() -> CreateIssueBuilder<'a> {
        CreateIssueBuilder::default()
    }
}

impl ReturnsJsonResponse for CreateIssue<'_> {}
impl NoPagination for CreateIssue<'_> {}

impl Endpoint for CreateIssue<'_> {
    fn method(&self) -> Method {
        Method::POST
    }

    fn endpoint(&self) -> Cow<'static, str> {
        "issues.json".into()
    }

    fn body(&self) -> Result<Option<(&'static str, Vec<u8>)>, crate::Error> {
        Ok(Some((
            "application/json",
            serde_json::to_vec(&IssueWrapper::<CreateIssue> {
                issue: (*self).to_owned(),
            })?,
        )))
    }
}

/// An issue field which [UpdateIssue] can clear (set to no value)
///
/// Fields not listed here can be emptied by setting them to an empty value
/// instead, e.g. an empty description or a done ratio of 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ClearableIssueField {
    /// the issue category
    Category,
    /// the target version
    Version,
    /// the assignee
    AssignedTo,
    /// the parent issue
    ParentIssue,
    /// the estimated hours
    EstimatedHours,
    /// the start date
    StartDate,
    /// the due date
    DueDate,
}

impl ClearableIssueField {
    /// the name of the field in the JSON body of [UpdateIssue]
    #[must_use]
    pub const fn json_name(self) -> &'static str {
        match self {
            Self::Category => "category_id",
            Self::Version => "fixed_version_id",
            Self::AssignedTo => "assigned_to_id",
            Self::ParentIssue => "parent_issue_id",
            Self::EstimatedHours => "estimated_hours",
            Self::StartDate => "start_date",
            Self::DueDate => "due_date",
        }
    }

    /// the JSON value sent in the body of [UpdateIssue] to clear the field
    ///
    /// This is `null` for most fields, but Redmine's `Issue#safe_attributes=`
    /// silently ignores a falsy `assigned_to_id`, so the assignee is cleared
    /// with an empty string instead, like the web UI does.
    #[must_use]
    pub const fn clear_value(self) -> serde_json::Value {
        match self {
            Self::AssignedTo => serde_json::Value::String(String::new()),
            Self::Category
            | Self::Version
            | Self::ParentIssue
            | Self::EstimatedHours
            | Self::StartDate
            | Self::DueDate => serde_json::Value::Null,
        }
    }
}

/// The endpoint to update an existing Redmine issue
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Builder, Serialize)]
#[builder(setter(strip_option), build_fn(validate = "Self::validate"))]
pub struct UpdateIssue<'a> {
    /// id of the issue to update
    #[serde(skip_serializing)]
    id: u64,
    /// project for the issue
    #[builder(default)]
    project_id: Option<u64>,
    /// tracker for the issue
    #[builder(default)]
    tracker_id: Option<u64>,
    /// status of the issue
    #[builder(default)]
    status_id: Option<u64>,
    /// issue priority
    #[builder(default)]
    priority_id: Option<u64>,
    /// issue subject
    #[builder(setter(into), default)]
    subject: Option<Cow<'a, str>>,
    /// issue description
    #[builder(setter(into), default)]
    description: Option<Cow<'a, str>>,
    /// issue category
    #[builder(default)]
    category_id: Option<u64>,
    /// ID of the Target Versions (previously called 'Fixed Version' and still referred to as such in the API)
    #[builder(default, setter(name = "version"))]
    fixed_version_id: Option<u64>,
    /// user/group id the issue will be assigned to
    #[builder(default)]
    assigned_to_id: Option<u64>,
    /// Id of the parent issue
    #[builder(default)]
    parent_issue_id: Option<u64>,
    /// custom field values
    #[builder(default)]
    custom_fields: Option<Vec<CustomField<'a>>>,
    /// user ids of watchers of the issue
    #[builder(default)]
    watcher_user_ids: Option<Vec<u64>>,
    /// is the issue private (only visible to roles that have the relevant permission enabled)
    #[builder(default)]
    is_private: Option<bool>,
    /// estimated hours it will take to implement this issue
    #[builder(default)]
    estimated_hours: Option<f64>,
    /// the start date for the issue
    #[builder(default)]
    start_date: Option<time::Date>,
    /// the due date for the issue
    #[builder(default)]
    due_date: Option<time::Date>,
    /// the percentage done (0-100)
    #[builder(default)]
    done_ratio: Option<u64>,
    /// add a comment (note)
    #[builder(default)]
    notes: Option<Cow<'a, str>>,
    /// is the added comment/note private
    #[builder(default)]
    private_notes: Option<bool>,
    /// attachments (files)
    #[builder(default)]
    uploads: Option<Vec<UploadedAttachment<'a>>>,
    /// fields to clear, sent as [ClearableIssueField::clear_value]; a field
    /// can not be both set and cleared
    #[serde(skip_serializing)]
    #[builder(default)]
    clear: Option<Vec<ClearableIssueField>>,
}

impl UpdateIssueBuilder<'_> {
    /// ensures that no field is both set and cleared when [Self::build()] is called
    fn validate(&self) -> Result<(), String> {
        let Some(Some(clear)) = &self.clear else {
            return Ok(());
        };
        for field in clear {
            let set = match field {
                ClearableIssueField::Category => matches!(self.category_id, Some(Some(_))),
                ClearableIssueField::Version => matches!(self.fixed_version_id, Some(Some(_))),
                ClearableIssueField::AssignedTo => matches!(self.assigned_to_id, Some(Some(_))),
                ClearableIssueField::ParentIssue => {
                    matches!(self.parent_issue_id, Some(Some(_)))
                }
                ClearableIssueField::EstimatedHours => {
                    matches!(self.estimated_hours, Some(Some(_)))
                }
                ClearableIssueField::StartDate => matches!(self.start_date, Some(Some(_))),
                ClearableIssueField::DueDate => matches!(self.due_date, Some(Some(_))),
            };
            if set {
                return Err(format!(
                    "{} can not be both set and cleared",
                    field.json_name()
                ));
            }
        }
        Ok(())
    }
}

impl<'a> UpdateIssue<'a> {
    /// Create a builder for the endpoint.
    #[must_use]
    pub fn builder() -> UpdateIssueBuilder<'a> {
        UpdateIssueBuilder::default()
    }
}

impl UpdateIssue<'_> {
    /// the issue part of the body, with the cleared fields set to their
    /// [ClearableIssueField::clear_value]
    fn json_issue(&self) -> Result<serde_json::Value, serde_json::Error> {
        let mut issue = serde_json::to_value(self)?;
        if let (Some(clear), Some(fields)) = (&self.clear, issue.as_object_mut()) {
            for field in clear {
                fields.insert(field.json_name().to_owned(), field.clear_value());
            }
        }
        Ok(issue)
    }
}

impl Endpoint for UpdateIssue<'_> {
    fn method(&self) -> Method {
        Method::PUT
    }

    fn endpoint(&self) -> Cow<'static, str> {
        format!("issues/{}.json", self.id).into()
    }

    fn body(&self) -> Result<Option<(&'static str, Vec<u8>)>, crate::Error> {
        Ok(Some((
            "application/json",
            serde_json::to_vec(&IssueWrapper {
                issue: self.json_issue()?,
            })?,
        )))
    }
}

/// The endpoint to delete a Redmine issue
#[derive(Debug, Clone, Builder)]
#[builder(setter(strip_option))]
pub struct DeleteIssue {
    /// id of the issue to delete
    id: u64,
}

impl DeleteIssue {
    /// Create a builder for the endpoint.
    #[must_use]
    pub fn builder() -> DeleteIssueBuilder {
        DeleteIssueBuilder::default()
    }
}

impl Endpoint for DeleteIssue {
    fn method(&self) -> Method {
        Method::DELETE
    }

    fn endpoint(&self) -> Cow<'static, str> {
        format!("issues/{}.json", self.id).into()
    }
}

/// The endpoint to add a Redmine user as a watcher on a Redmine issue
#[derive(Debug, Clone, Builder, Serialize)]
#[builder(setter(strip_option))]
pub struct AddWatcher {
    /// id of the issue to add the watcher to
    #[serde(skip_serializing)]
    issue_id: u64,
    /// id of the user to add as a watcher
    user_id: u64,
}

impl AddWatcher {
    /// Create a builder for the endpoint.
    #[must_use]
    pub fn builder() -> AddWatcherBuilder {
        AddWatcherBuilder::default()
    }
}

impl Endpoint for AddWatcher {
    fn method(&self) -> Method {
        Method::POST
    }

    fn endpoint(&self) -> Cow<'static, str> {
        format!("issues/{}/watchers.json", self.issue_id).into()
    }

    fn body(&self) -> Result<Option<(&'static str, Vec<u8>)>, crate::Error> {
        Ok(Some(("application/json", serde_json::to_vec(self)?)))
    }
}

/// The endpoint to remove a Redmine user from a Redmine issue as a watcher
#[derive(Debug, Clone, Builder)]
#[builder(setter(strip_option))]
pub struct RemoveWatcher {
    /// id of the issue to remove the watcher from
    issue_id: u64,
    /// id of the user to remove as a watcher
    user_id: u64,
}

impl RemoveWatcher {
    /// Create a builder for the endpoint.
    #[must_use]
    pub fn builder() -> RemoveWatcherBuilder {
        RemoveWatcherBuilder::default()
    }
}

impl Endpoint for RemoveWatcher {
    fn method(&self) -> Method {
        Method::DELETE
    }

    fn endpoint(&self) -> Cow<'static, str> {
        format!("issues/{}/watchers/{}.json", self.issue_id, self.user_id).into()
    }
}

/// The endpoint to update a journal (a comment and/or change entry) of an
/// issue, i.e. to edit the notes of a comment or to make it private or public
///
/// The journal ids are returned in [Issue::journals] when fetching an issue
/// with [GetIssue] and [IssueInclude::Journals].
///
/// This endpoint was added in Redmine 5.0.
///
/// Permissions on the Redmine side:
///
/// - the user needs either the "Edit notes" permission or the "Edit own
///   notes" permission and to be the author of the journal, otherwise Redmine
///   responds with 403 Forbidden, even if only `private_notes` is changed
/// - `private_notes` additionally requires the "Set notes as private"
///   permission, without it Redmine silently ignores that field
///
/// Setting the notes of a journal to an empty string removes the comment but
/// keeps the journal (and any attribute changes recorded in it).
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Builder, Serialize)]
#[builder(setter(strip_option), build_fn(validate = "Self::validate"))]
pub struct UpdateJournal<'a> {
    /// id of the journal to update
    #[serde(skip_serializing)]
    id: u64,
    /// the new notes (comment text) of the journal
    #[builder(setter(into), default)]
    notes: Option<Cow<'a, str>>,
    /// whether the notes of the journal are private
    #[builder(default)]
    private_notes: Option<bool>,
}

impl UpdateJournalBuilder<'_> {
    /// ensures that at least one field is changed when [Self::build()] is
    /// called since Redmine responds with an internal server error to an
    /// update without any journal attributes
    fn validate(&self) -> Result<(), String> {
        if matches!(self.notes, None | Some(None))
            && matches!(self.private_notes, None | Some(None))
        {
            return Err("at least one of notes and private_notes has to be set".to_owned());
        }
        Ok(())
    }
}

impl<'a> UpdateJournal<'a> {
    /// Create a builder for the endpoint.
    #[must_use]
    pub fn builder() -> UpdateJournalBuilder<'a> {
        UpdateJournalBuilder::default()
    }
}

impl Endpoint for UpdateJournal<'_> {
    fn method(&self) -> Method {
        Method::PUT
    }

    fn endpoint(&self) -> Cow<'static, str> {
        format!("journals/{}.json", self.id).into()
    }

    fn body(&self) -> Result<Option<(&'static str, Vec<u8>)>, crate::Error> {
        Ok(Some((
            "application/json",
            serde_json::to_vec(&JournalWrapper::<&UpdateJournal> { journal: self })?,
        )))
    }
}

/// A lot of APIs in Redmine wrap their data in an extra layer, this is a
/// helper struct for outer layers with a journal field holding the inner data
#[derive(Debug, Clone, PartialEq, Eq, Serialize, serde::Deserialize)]
pub struct JournalWrapper<T> {
    /// to parse JSON with a journal key
    pub journal: T,
}

/// helper struct for outer layers with a issues field holding the inner data
#[derive(Debug, Clone, PartialEq, Eq, Serialize, serde::Deserialize)]
pub struct IssuesWrapper<T> {
    /// to parse JSON with issues key
    pub issues: Vec<T>,
}

/// A lot of APIs in Redmine wrap their data in an extra layer, this is a
/// helper struct for outer layers with a issue field holding the inner data
#[derive(Debug, Clone, PartialEq, Eq, Serialize, serde::Deserialize)]
pub struct IssueWrapper<T> {
    /// to parse JSON with an issue key
    pub issue: T,
}

#[cfg(test)]
pub(crate) mod test {
    use super::*;
    use crate::api::ResponsePage;
    use crate::api::test_helpers::{create_issue, with_project};
    use pretty_assertions::assert_eq;
    use std::error::Error;
    use tokio::sync::RwLock;
    use tracing_test::traced_test;

    /// needed so we do not get 404s when listing while
    /// creating/deleting or creating/updating/deleting
    pub static ISSUES_LOCK: RwLock<()> = RwLock::const_new(());

    #[traced_test]
    #[test]
    fn test_list_issues_first_page() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;
        let endpoint = ListIssues::builder().build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;
        Ok(())
    }

    /// this version of the test will load all pages of issues which means it
    /// can take a while (a minute or more) so you need to use --include-ignored
    /// or --ignored to run it
    #[traced_test]
    #[test]
    #[ignore = "loads all pages of issues; runtime ~1m, run with --include-ignored"]
    fn test_list_issues_all_pages() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;
        let endpoint = ListIssues::builder().build()?;
        redmine.json_response_body_all_pages::<_, Issue>(&endpoint)?;
        Ok(())
    }

    /// this version of the test will load all pages of issues which means it
    /// can take a while (a minute or more) so you need to use --include-ignored
    /// or --ignored to run it
    #[function_name::named]
    #[traced_test]
    #[test]
    #[ignore = "loads all pages of issues; runtime ~1m, run with --include-ignored"]
    fn test_list_issues_all_pages_iter() -> Result<(), Box<dyn Error>> {
        let _w_issues = ISSUES_LOCK.blocking_write();
        let name = format!("unittest_{}", function_name!());
        with_project(&name, |redmine, project_id, _name| {
            create_issue(redmine, project_id, "Test issue for listing")?;
            let endpoint = ListIssues::builder().build()?;
            let mut i = 0;
            for issue in redmine.json_response_body_all_pages_iter::<_, Issue>(&endpoint) {
                let _issue = issue?;
                i += 1;
            }
            assert!(i > 0);
            Ok(())
        })?;
        Ok(())
    }

    /// this version of the test will load all pages of issues which means it
    /// can take a while (a minute or more) so you need to use --include-ignored
    /// or --ignored to run it
    #[function_name::named]
    #[traced_test]
    #[test]
    #[ignore = "loads all pages of issues; runtime ~1m, run with --include-ignored"]
    fn test_list_issues_all_pages_stream() -> Result<(), Box<dyn Error>> {
        let _w_issues = ISSUES_LOCK.blocking_write();
        let name = format!("unittest_{}", function_name!());
        // the fixture setup uses the blocking client which can not be used
        // inside an async runtime so we only use the runtime for the actual
        // stream test
        with_project(&name, |redmine, project_id, _name| {
            create_issue(redmine, project_id, "Test issue for listing")?;
            tokio::runtime::Runtime::new()?.block_on(async {
                let redmine = crate::api::RedmineAsync::from_env(
                    reqwest::Client::builder().tls_backend_rustls().build()?,
                )?;
                let endpoint = ListIssues::builder().build()?;
                let mut i = 0;
                let mut stream = redmine.json_response_body_all_pages_stream::<_, Issue>(&endpoint);
                while let Some(issue) = <_ as futures::stream::StreamExt>::next(&mut stream).await {
                    let _issue = issue?;
                    i += 1;
                }
                assert!(i > 0);
                Ok::<_, Box<dyn Error>>(())
            })
        })?;
        Ok(())
    }

    #[function_name::named]
    #[traced_test]
    #[test]
    fn test_get_issue() -> Result<(), Box<dyn Error>> {
        let _w_issues = ISSUES_LOCK.blocking_write();
        let name = format!("unittest_{}", function_name!());
        with_project(&name, |redmine, project_id, _name| {
            let issue = create_issue(redmine, project_id, "Test issue for get")?;
            let endpoint = GetIssue::builder().id(issue.id).build()?;
            let IssueWrapper { issue: fetched } =
                redmine.json_response_body::<_, IssueWrapper<Issue>>(&endpoint)?;
            assert_eq!(fetched.id, issue.id);
            Ok(())
        })?;
        Ok(())
    }

    #[function_name::named]
    #[traced_test]
    #[test]
    fn test_get_issue_allowed_statuses() -> Result<(), Box<dyn Error>> {
        let _w_issues = ISSUES_LOCK.blocking_write();
        let name = format!("unittest_{}", function_name!());
        with_project(&name, |redmine, project_id, _name| {
            let issue = create_issue(redmine, project_id, "Test issue for allowed statuses")?;
            let endpoint = GetIssue::builder().id(issue.id).build()?;
            let IssueWrapper { issue: without } =
                redmine.json_response_body::<_, IssueWrapper<Issue>>(&endpoint)?;
            assert_eq!(without.allowed_statuses, None);
            let endpoint = GetIssue::builder()
                .id(issue.id)
                .include(vec![IssueInclude::AllowedStatuses])
                .build()?;
            let IssueWrapper { issue: with } =
                redmine.json_response_body::<_, IssueWrapper<Issue>>(&endpoint)?;
            assert!(with.allowed_statuses.is_some());
            Ok(())
        })?;
        Ok(())
    }

    #[function_name::named]
    #[traced_test]
    #[test]
    fn test_create_issue() -> Result<(), Box<dyn Error>> {
        let _w_issues = ISSUES_LOCK.blocking_write();
        let name = format!("unittest_{}", function_name!());
        with_project(&name, |redmine, project_id, _| {
            let create_endpoint = super::CreateIssue::builder()
                .project_id(project_id)
                .subject("old test subject")
                .build()?;
            redmine.json_response_body::<_, IssueWrapper<Issue>>(&create_endpoint)?;
            Ok(())
        })?;
        Ok(())
    }

    #[function_name::named]
    #[traced_test]
    #[test]
    fn test_update_issue() -> Result<(), Box<dyn Error>> {
        let _w_issues = ISSUES_LOCK.blocking_write();
        let name = format!("unittest_{}", function_name!());
        with_project(&name, |redmine, project_id, _name| {
            let create_endpoint = super::CreateIssue::builder()
                .project_id(project_id)
                .subject("old test subject")
                .build()?;
            let IssueWrapper { issue }: IssueWrapper<Issue> =
                redmine.json_response_body::<_, _>(&create_endpoint)?;
            let update_endpoint = super::UpdateIssue::builder()
                .id(issue.id)
                .subject("New test subject")
                .build()?;
            redmine.ignore_response_body::<_>(&update_endpoint)?;
            Ok(())
        })?;
        Ok(())
    }

    #[function_name::named]
    #[traced_test]
    #[test]
    fn test_create_and_update_issue_dates_and_done_ratio() -> Result<(), Box<dyn Error>> {
        let _w_issues = ISSUES_LOCK.blocking_write();
        let name = format!("unittest_{}", function_name!());
        with_project(&name, |redmine, project_id, _name| {
            let create_endpoint = super::CreateIssue::builder()
                .project_id(project_id)
                .subject("test subject")
                .start_date(time::macros::date!(2026 - 01 - 05))
                .due_date(time::macros::date!(2026 - 01 - 30))
                .done_ratio(20)
                .build()?;
            let IssueWrapper { issue }: IssueWrapper<Issue> =
                redmine.json_response_body::<_, _>(&create_endpoint)?;
            assert_eq!(issue.start_date, Some(time::macros::date!(2026 - 01 - 05)));
            assert_eq!(issue.due_date, Some(time::macros::date!(2026 - 01 - 30)));
            assert_eq!(issue.done_ratio, 20);
            let update_endpoint = super::UpdateIssue::builder()
                .id(issue.id)
                .start_date(time::macros::date!(2026 - 02 - 02))
                .due_date(time::macros::date!(2026 - 02 - 27))
                .done_ratio(60)
                .build()?;
            redmine.ignore_response_body::<_>(&update_endpoint)?;
            let get_endpoint = GetIssue::builder().id(issue.id).build()?;
            let IssueWrapper { issue }: IssueWrapper<Issue> =
                redmine.json_response_body::<_, _>(&get_endpoint)?;
            assert_eq!(issue.start_date, Some(time::macros::date!(2026 - 02 - 02)));
            assert_eq!(issue.due_date, Some(time::macros::date!(2026 - 02 - 27)));
            assert_eq!(issue.done_ratio, 60);
            Ok(())
        })?;
        Ok(())
    }

    #[test]
    fn test_update_issue_clear_fields_body() -> Result<(), Box<dyn Error>> {
        let endpoint = super::UpdateIssue::builder()
            .id(1)
            .subject("new subject")
            .clear(vec![
                ClearableIssueField::Category,
                ClearableIssueField::AssignedTo,
                ClearableIssueField::DueDate,
            ])
            .build()?;
        let Some((_, body)) = endpoint.body()? else {
            return Err("update issue has no body".into());
        };
        let body: serde_json::Value = serde_json::from_slice(&body)?;
        assert_eq!(
            body,
            serde_json::json!({
                "issue": {
                    "subject": "new subject",
                    "category_id": null,
                    "assigned_to_id": "",
                    "due_date": null,
                }
            })
        );
        Ok(())
    }

    #[test]
    fn test_update_issue_set_and_clear_same_field() {
        let result = super::UpdateIssue::builder()
            .id(1)
            .category_id(3)
            .clear(vec![ClearableIssueField::Category])
            .build();
        assert_eq!(
            result.map_err(|e| e.to_string()).err(),
            Some("category_id can not be both set and cleared".to_owned())
        );
    }

    #[function_name::named]
    #[traced_test]
    #[test]
    fn test_update_issue_clear_fields() -> Result<(), Box<dyn Error>> {
        let _w_issues = ISSUES_LOCK.blocking_write();
        let name = format!("unittest_{}", function_name!());
        with_project(&name, |redmine, project_id, name| {
            let category_endpoint = crate::api::issue_categories::CreateIssueCategory::builder()
                .project_id_or_name(name)
                .name("Unittest Issue Category")
                .build()?;
            let crate::api::issue_categories::IssueCategoryWrapper { issue_category } =
                redmine
                    .json_response_body::<_, crate::api::issue_categories::IssueCategoryWrapper<
                        crate::api::issue_categories::IssueCategory,
                    >>(&category_endpoint)?;
            let version_endpoint = crate::api::versions::CreateVersion::builder()
                .project_id_or_name(name)
                .name("Unittest Version")
                .build()?;
            let crate::api::versions::VersionWrapper { version } = redmine
                .json_response_body::<_, crate::api::versions::VersionWrapper<
                    crate::api::versions::Version,
                >>(&version_endpoint)?;
            let parent_endpoint = super::CreateIssue::builder()
                .project_id(project_id)
                .subject("parent")
                .build()?;
            let IssueWrapper { issue: parent }: IssueWrapper<Issue> =
                redmine.json_response_body::<_, _>(&parent_endpoint)?;
            let my_account_endpoint = crate::api::my_account::GetMyAccount::builder().build()?;
            let crate::api::users::UserWrapper { user: my_account } = redmine
                .json_response_body::<_, crate::api::users::UserWrapper<
                    crate::api::my_account::MyAccount,
                >>(&my_account_endpoint)?;
            let create_endpoint = super::CreateIssue::builder()
                .project_id(project_id)
                .subject("test subject")
                .assigned_to_id(my_account.id)
                .category_id(issue_category.id)
                .version(version.id)
                .parent_issue_id(parent.id)
                .estimated_hours(2.5)
                .start_date(time::macros::date!(2026 - 01 - 05))
                .due_date(time::macros::date!(2026 - 01 - 30))
                .build()?;
            let IssueWrapper { issue }: IssueWrapper<Issue> =
                redmine.json_response_body::<_, _>(&create_endpoint)?;
            assert!(issue.category.is_some());
            assert!(issue.version.is_some());
            assert!(issue.assigned_to.is_some());
            assert!(issue.parent.is_some());
            assert_eq!(issue.estimated_hours, Some(2.5));
            let update_endpoint = super::UpdateIssue::builder()
                .id(issue.id)
                .clear(vec![
                    ClearableIssueField::Category,
                    ClearableIssueField::Version,
                    ClearableIssueField::AssignedTo,
                    ClearableIssueField::ParentIssue,
                    ClearableIssueField::EstimatedHours,
                    ClearableIssueField::StartDate,
                    ClearableIssueField::DueDate,
                ])
                .build()?;
            redmine.ignore_response_body::<_>(&update_endpoint)?;
            let get_endpoint = GetIssue::builder().id(issue.id).build()?;
            let IssueWrapper { issue }: IssueWrapper<Issue> =
                redmine.json_response_body::<_, _>(&get_endpoint)?;
            assert!(issue.category.is_none());
            assert!(issue.version.is_none());
            assert!(issue.assigned_to.is_none());
            assert!(issue.parent.is_none());
            assert_eq!(issue.estimated_hours, None);
            assert_eq!(issue.start_date, None);
            assert_eq!(issue.due_date, None);
            Ok(())
        })?;
        Ok(())
    }

    #[test]
    fn test_update_journal_body() -> Result<(), Box<dyn Error>> {
        let endpoint = super::UpdateJournal::builder()
            .id(42)
            .notes("changed notes")
            .private_notes(true)
            .build()?;
        assert_eq!(endpoint.endpoint(), "journals/42.json");
        let Some((_, body)) = endpoint.body()? else {
            return Err("update journal has no body".into());
        };
        let body: serde_json::Value = serde_json::from_slice(&body)?;
        assert_eq!(
            body,
            serde_json::json!({
                "journal": {
                    "notes": "changed notes",
                    "private_notes": true,
                }
            })
        );
        let endpoint = super::UpdateJournal::builder()
            .id(42)
            .private_notes(false)
            .build()?;
        let Some((_, body)) = endpoint.body()? else {
            return Err("update journal has no body".into());
        };
        let body: serde_json::Value = serde_json::from_slice(&body)?;
        assert_eq!(
            body,
            serde_json::json!({
                "journal": {
                    "private_notes": false,
                }
            })
        );
        Ok(())
    }

    #[test]
    fn test_update_journal_without_changes() {
        let result = super::UpdateJournal::builder().id(42).build();
        assert_eq!(
            result.map_err(|e| e.to_string()).err(),
            Some("at least one of notes and private_notes has to be set".to_owned())
        );
    }

    /// fetches the journals of the given issue
    fn issue_journals(
        redmine: &crate::api::Redmine,
        issue_id: u64,
    ) -> Result<Vec<Journal>, Box<dyn Error>> {
        let endpoint = GetIssue::builder()
            .id(issue_id)
            .include(vec![IssueInclude::Journals])
            .build()?;
        let IssueWrapper { issue } =
            redmine.json_response_body::<_, IssueWrapper<Issue>>(&endpoint)?;
        issue
            .journals
            .ok_or_else(|| "issue fetched with journals has no journals".into())
    }

    #[function_name::named]
    #[traced_test]
    #[test]
    fn test_update_journal() -> Result<(), Box<dyn Error>> {
        let _w_issues = ISSUES_LOCK.blocking_write();
        let name = format!("unittest_{}", function_name!());
        with_project(&name, |redmine, project_id, _name| {
            let issue = create_issue(redmine, project_id, "Test issue for journal updates")?;
            let comment_endpoint = super::UpdateIssue::builder()
                .id(issue.id)
                .notes(Cow::Borrowed("original notes"))
                .build()?;
            redmine.ignore_response_body::<_>(&comment_endpoint)?;
            let journals = issue_journals(redmine, issue.id)?;
            let [journal] = journals.as_slice() else {
                return Err(format!("expected exactly one journal, got {journals:?}").into());
            };
            assert_eq!(journal.notes.as_deref(), Some("original notes"));
            assert!(!journal.private_notes);
            let journal_id = journal.id;

            let update_endpoint = super::UpdateJournal::builder()
                .id(journal_id)
                .notes("changed notes")
                .private_notes(true)
                .build()?;
            redmine.ignore_response_body::<_>(&update_endpoint)?;
            let journals = issue_journals(redmine, issue.id)?;
            let [journal] = journals.as_slice() else {
                return Err(format!("expected exactly one journal, got {journals:?}").into());
            };
            assert_eq!(journal.id, journal_id);
            assert_eq!(journal.notes.as_deref(), Some("changed notes"));
            assert!(journal.private_notes);
            assert!(journal.updated_by.is_some());

            let update_endpoint = super::UpdateJournal::builder()
                .id(journal_id)
                .private_notes(false)
                .build()?;
            redmine.ignore_response_body::<_>(&update_endpoint)?;
            let journals = issue_journals(redmine, issue.id)?;
            let [journal] = journals.as_slice() else {
                return Err(format!("expected exactly one journal, got {journals:?}").into());
            };
            assert_eq!(journal.notes.as_deref(), Some("changed notes"));
            assert!(!journal.private_notes);
            Ok(())
        })?;
        Ok(())
    }

    #[function_name::named]
    #[traced_test]
    #[test]
    fn test_delete_issue() -> Result<(), Box<dyn Error>> {
        let _w_issues = ISSUES_LOCK.blocking_write();
        let name = format!("unittest_{}", function_name!());
        with_project(&name, |redmine, project_id, _name| {
            let create_endpoint = super::CreateIssue::builder()
                .project_id(project_id)
                .subject("test subject")
                .build()?;
            let IssueWrapper { issue }: IssueWrapper<Issue> =
                redmine.json_response_body::<_, _>(&create_endpoint)?;
            let delete_endpoint = super::DeleteIssue::builder().id(issue.id).build()?;
            redmine.ignore_response_body::<_>(&delete_endpoint)?;
            Ok(())
        })?;
        Ok(())
    }

    /// this tests if any of the results contain a field we are not deserializing
    ///
    /// this will only catch fields we missed if they are part of the response but
    /// it is better than nothing
    #[traced_test]
    #[test]
    fn test_completeness_issue_type_first_page() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;
        let endpoint = ListIssues::builder()
            .include(vec![
                IssueListInclude::TimeEntries,
                IssueListInclude::Relations,
            ])
            .build()?;
        let ResponsePage {
            values,
            total_count: _,
            offset: _,
            limit: _,
        } = redmine.json_response_body_page::<_, serde_json::Value>(&endpoint, 0, 100)?;
        for value in values {
            let o: Issue = serde_json::from_value(value.clone())?;
            let reserialized = serde_json::to_value(o)?;
            let expected_value = if let serde_json::Value::Object(obj) = value {
                let mut expected_obj = obj.clone();
                if obj
                    .get("total_estimated_hours")
                    .is_some_and(|v| *v == serde_json::Value::Null)
                {
                    expected_obj.remove("total_estimated_hours");
                }
                serde_json::Value::Object(expected_obj)
            } else {
                value
            };
            assert_eq!(expected_value, reserialized);
        }
        Ok(())
    }

    /// this tests if any of the results contain a field we are not deserializing
    ///
    /// this will only catch fields we missed if they are part of the response but
    /// it is better than nothing
    ///
    /// this version of the test will load all pages of issues which means it
    /// can take a while (a minute or more) so you need to use --include-ignored
    /// or --ignored to run it
    #[traced_test]
    #[test]
    #[ignore = "loads all pages of issues; runtime ~1m, run with --include-ignored"]
    fn test_completeness_issue_type_all_pages() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;
        let endpoint = ListIssues::builder()
            .include(vec![
                IssueListInclude::TimeEntries,
                IssueListInclude::Relations,
            ])
            .build()?;
        let values = redmine.json_response_body_all_pages::<_, serde_json::Value>(&endpoint)?;
        for value in values {
            let o: Issue = serde_json::from_value(value.clone())?;
            let reserialized = serde_json::to_value(o)?;
            let expected_value = if let serde_json::Value::Object(obj) = value {
                let mut expected_obj = obj.clone();
                if obj
                    .get("total_estimated_hours")
                    .is_some_and(|v| *v == serde_json::Value::Null)
                {
                    expected_obj.remove("total_estimated_hours");
                }
                serde_json::Value::Object(expected_obj)
            } else {
                value
            };
            assert_eq!(expected_value, reserialized);
        }
        Ok(())
    }

    /// this tests if any of the results contain a field we are not deserializing
    ///
    /// this will only catch fields we missed if they are part of the response but
    /// it is better than nothing
    ///
    /// this version of the test will load all pages of issues and the individual
    /// issues for each via GetIssue which means it
    /// can take a while (about 400 seconds) so you need to use --include-ignored
    /// or --ignored to run it
    #[traced_test]
    #[test]
    #[ignore = "fetches every issue via GetIssue; runtime ~400s, run with --include-ignored"]
    fn test_completeness_issue_type_all_pages_all_issue_details() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;
        let endpoint = ListIssues::builder()
            .include(vec![
                IssueListInclude::TimeEntries,
                IssueListInclude::Relations,
            ])
            .build()?;
        let issues = redmine.json_response_body_all_pages::<_, Issue>(&endpoint)?;
        for issue in issues {
            let get_endpoint = GetIssue::builder()
                .id(issue.id)
                .include(vec![
                    IssueInclude::Attachments,
                    IssueInclude::Children,
                    IssueInclude::Changesets,
                    IssueInclude::Relations,
                    IssueInclude::Journals,
                    IssueInclude::Watchers,
                    IssueInclude::AllowedStatuses,
                ])
                .build()?;
            let IssueWrapper { issue: mut value } =
                redmine.json_response_body::<_, IssueWrapper<serde_json::Value>>(&get_endpoint)?;
            let o: Issue = serde_json::from_value(value.clone())?;
            // workaround for the fact that the field total_estimated_hours is put into the result
            // when its null in the GetIssue endpoint but not in the ListIssues one
            // we can only do one or the other in our JSON serialization unless we want to add
            // extra fields just to keep track of the missing field vs. field with null value
            // difference
            let value_object = value.as_object_mut().unwrap();
            if value_object.get("total_estimated_hours") == Some(&serde_json::Value::Null) {
                value_object.remove("total_estimated_hours");
            }
            let reserialized = serde_json::to_value(o)?;
            assert_eq!(value, reserialized);
        }
        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_created_on_filter_exact_match() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let dt = time::macros::datetime!(2023-01-15 10:30:00 UTC);
        let endpoint = ListIssues::builder()
            .created_on(DateTimeFilterPast::ExactMatch(dt))
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_created_on_filter_range() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let dt_start = time::macros::datetime!(2023-01-01 00:00:00 UTC);
        let dt_end = time::macros::datetime!(2023-01-31 23:59:59 UTC);
        let endpoint = ListIssues::builder()
            .created_on(DateTimeFilterPast::Range(dt_start, dt_end))
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_created_on_filter_less_than_or_equal() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let dt = time::macros::datetime!(2023-01-15 10:30:00 UTC);
        let endpoint = ListIssues::builder()
            .created_on(DateTimeFilterPast::LessThanOrEqual(dt))
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_created_on_filter_greater_than_or_equal() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let dt = time::macros::datetime!(2023-01-15 10:30:00 UTC);
        let endpoint = ListIssues::builder()
            .created_on(DateTimeFilterPast::GreaterThanOrEqual(dt))
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_created_on_filter_less_than_days_ago() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .created_on(DateTimeFilterPast::LessThanDaysAgo(5))
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_created_on_filter_more_than_days_ago() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .created_on(DateTimeFilterPast::MoreThanDaysAgo(10))
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_created_on_filter_within_past_days() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .created_on(DateTimeFilterPast::WithinPastDays(7))
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_created_on_filter_exact_days_ago() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .created_on(DateTimeFilterPast::ExactDaysAgo(3))
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_created_on_filter_today() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .created_on(DateTimeFilterPast::Today)
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_created_on_filter_yesterday() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .created_on(DateTimeFilterPast::Yesterday)
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_created_on_filter_this_week() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .created_on(DateTimeFilterPast::ThisWeek)
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_created_on_filter_last_week() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .created_on(DateTimeFilterPast::LastWeek)
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_created_on_filter_last_two_weeks() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .created_on(DateTimeFilterPast::LastTwoWeeks)
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_created_on_filter_this_month() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .created_on(DateTimeFilterPast::ThisMonth)
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_created_on_filter_last_month() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .created_on(DateTimeFilterPast::LastMonth)
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_created_on_filter_this_year() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .created_on(DateTimeFilterPast::ThisYear)
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_created_on_filter_unset() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .created_on(DateTimeFilterPast::Unset)
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_created_on_filter_any() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .created_on(DateTimeFilterPast::Any)
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_updated_on_filter_exact_match() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let dt = time::macros::datetime!(2023-01-15 10:30:00 UTC);
        let endpoint = ListIssues::builder()
            .updated_on(DateTimeFilterPast::ExactMatch(dt))
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_updated_on_filter_range() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let dt_start = time::macros::datetime!(2023-01-01 00:00:00 UTC);
        let dt_end = time::macros::datetime!(2023-01-31 23:59:59 UTC);
        let endpoint = ListIssues::builder()
            .updated_on(DateTimeFilterPast::Range(dt_start, dt_end))
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_updated_on_filter_less_than_or_equal() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let dt = time::macros::datetime!(2023-01-15 10:30:00 UTC);
        let endpoint = ListIssues::builder()
            .updated_on(DateTimeFilterPast::LessThanOrEqual(dt))
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_updated_on_filter_greater_than_or_equal() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let dt = time::macros::datetime!(2023-01-15 10:30:00 UTC);
        let endpoint = ListIssues::builder()
            .updated_on(DateTimeFilterPast::GreaterThanOrEqual(dt))
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_updated_on_filter_less_than_days_ago() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .updated_on(DateTimeFilterPast::LessThanDaysAgo(5))
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_updated_on_filter_more_than_days_ago() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .updated_on(DateTimeFilterPast::MoreThanDaysAgo(10))
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_updated_on_filter_within_past_days() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .updated_on(DateTimeFilterPast::WithinPastDays(7))
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_updated_on_filter_exact_days_ago() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .updated_on(DateTimeFilterPast::ExactDaysAgo(3))
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_updated_on_filter_today() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .updated_on(DateTimeFilterPast::Today)
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_updated_on_filter_yesterday() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .updated_on(DateTimeFilterPast::Yesterday)
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_updated_on_filter_this_week() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .updated_on(DateTimeFilterPast::ThisWeek)
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_updated_on_filter_last_week() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .updated_on(DateTimeFilterPast::LastWeek)
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_updated_on_filter_last_two_weeks() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .updated_on(DateTimeFilterPast::LastTwoWeeks)
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_updated_on_filter_this_month() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .updated_on(DateTimeFilterPast::ThisMonth)
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_updated_on_filter_last_month() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .updated_on(DateTimeFilterPast::LastMonth)
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_updated_on_filter_this_year() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .updated_on(DateTimeFilterPast::ThisYear)
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_updated_on_filter_unset() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .updated_on(DateTimeFilterPast::Unset)
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_updated_on_filter_any() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .updated_on(DateTimeFilterPast::Any)
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_start_date_filter_exact_match() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let dt = time::macros::date!(2023 - 01 - 15);
        let endpoint = ListIssues::builder()
            .start_date(DateFilter::ExactMatch(dt))
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_start_date_filter_range() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let dt_start = time::macros::date!(2023 - 01 - 01);
        let dt_end = time::macros::date!(2023 - 01 - 31);
        let endpoint = ListIssues::builder()
            .start_date(DateFilter::Range(dt_start, dt_end))
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_start_date_filter_less_than_or_equal() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let dt = time::macros::date!(2023 - 01 - 15);
        let endpoint = ListIssues::builder()
            .start_date(DateFilter::LessThanOrEqual(dt))
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_start_date_filter_greater_than_or_equal() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let dt = time::macros::date!(2023 - 01 - 15);
        let endpoint = ListIssues::builder()
            .start_date(DateFilter::GreaterThanOrEqual(dt))
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_start_date_filter_less_than_days_ago() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .start_date(DateFilter::LessThanDaysAgo(5))
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_start_date_filter_more_than_days_ago() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .start_date(DateFilter::MoreThanDaysAgo(10))
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_start_date_filter_within_past_days() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .start_date(DateFilter::WithinPastDays(7))
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_start_date_filter_exact_days_ago() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .start_date(DateFilter::ExactDaysAgo(3))
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_start_date_filter_in_less_than_days() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .start_date(DateFilter::InLessThanDays(5))
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_start_date_filter_in_more_than_days() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .start_date(DateFilter::InMoreThanDays(10))
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_start_date_filter_within_future_days() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .start_date(DateFilter::WithinFutureDays(7))
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_start_date_filter_in_exact_days() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .start_date(DateFilter::InExactDays(3))
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_start_date_filter_today() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .start_date(DateFilter::Today)
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_start_date_filter_yesterday() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .start_date(DateFilter::Yesterday)
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_start_date_filter_tomorrow() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .start_date(DateFilter::Tomorrow)
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_start_date_filter_this_week() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .start_date(DateFilter::ThisWeek)
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_start_date_filter_last_week() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .start_date(DateFilter::LastWeek)
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_start_date_filter_last_two_weeks() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .start_date(DateFilter::LastTwoWeeks)
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_start_date_filter_next_week() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .start_date(DateFilter::NextWeek)
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_start_date_filter_this_month() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .start_date(DateFilter::ThisMonth)
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_start_date_filter_last_month() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .start_date(DateFilter::LastMonth)
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_start_date_filter_next_month() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .start_date(DateFilter::NextMonth)
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_start_date_filter_this_year() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .start_date(DateFilter::ThisYear)
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_start_date_filter_unset() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .start_date(DateFilter::Unset)
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_start_date_filter_any() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder().start_date(DateFilter::Any).build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_due_date_filter_exact_match() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let dt = time::macros::date!(2023 - 01 - 15);
        let endpoint = ListIssues::builder()
            .due_date(DateFilter::ExactMatch(dt))
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_due_date_filter_range() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let dt_start = time::macros::date!(2023 - 01 - 01);
        let dt_end = time::macros::date!(2023 - 01 - 31);
        let endpoint = ListIssues::builder()
            .due_date(DateFilter::Range(dt_start, dt_end))
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_due_date_filter_less_than_or_equal() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let dt = time::macros::date!(2023 - 01 - 15);
        let endpoint = ListIssues::builder()
            .due_date(DateFilter::LessThanOrEqual(dt))
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_due_date_filter_greater_than_or_equal() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let dt = time::macros::date!(2023 - 01 - 15);
        let endpoint = ListIssues::builder()
            .due_date(DateFilter::GreaterThanOrEqual(dt))
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_due_date_filter_less_than_days_ago() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .due_date(DateFilter::LessThanDaysAgo(5))
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_due_date_filter_more_than_days_ago() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .due_date(DateFilter::MoreThanDaysAgo(10))
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_due_date_filter_within_past_days() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .due_date(DateFilter::WithinPastDays(7))
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_due_date_filter_exact_days_ago() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .due_date(DateFilter::ExactDaysAgo(3))
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_due_date_filter_in_less_than_days() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .due_date(DateFilter::InLessThanDays(5))
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_due_date_filter_in_more_than_days() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .due_date(DateFilter::InMoreThanDays(10))
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_due_date_filter_within_future_days() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .due_date(DateFilter::WithinFutureDays(7))
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_due_date_filter_in_exact_days() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .due_date(DateFilter::InExactDays(3))
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_due_date_filter_today() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder().due_date(DateFilter::Today).build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_due_date_filter_yesterday() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .due_date(DateFilter::Yesterday)
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_due_date_filter_tomorrow() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .due_date(DateFilter::Tomorrow)
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_due_date_filter_this_week() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .due_date(DateFilter::ThisWeek)
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_due_date_filter_last_week() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .due_date(DateFilter::LastWeek)
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_due_date_filter_last_two_weeks() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .due_date(DateFilter::LastTwoWeeks)
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_due_date_filter_next_week() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .due_date(DateFilter::NextWeek)
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_due_date_filter_this_month() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .due_date(DateFilter::ThisMonth)
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_due_date_filter_last_month() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .due_date(DateFilter::LastMonth)
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_due_date_filter_next_month() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .due_date(DateFilter::NextMonth)
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_due_date_filter_this_year() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder()
            .due_date(DateFilter::ThisYear)
            .build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_due_date_filter_unset() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder().due_date(DateFilter::Unset).build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_due_date_filter_any() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder().due_date(DateFilter::Any).build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }

    #[traced_test]
    #[test]
    fn test_list_issues_child_id_filter() -> Result<(), Box<dyn Error>> {
        let _r_issues = ISSUES_LOCK.blocking_read();
        crate::api::test_helpers::setup()?;
        let redmine = crate::api::Redmine::from_env(
            reqwest::blocking::Client::builder()
                .tls_backend_rustls()
                .build()?,
        )?;

        let endpoint = ListIssues::builder().child_id(vec![123, 456]).build()?;
        redmine.json_response_body_page::<_, Issue>(&endpoint, 0, 25)?;

        Ok(())
    }
}
