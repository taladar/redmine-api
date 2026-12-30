# Changelog

## 0.14.3 - 2026-12-30 13:00:40Z

### ⚙️ Miscellaneous Tasks

- *(dependencies)* Update reqwest

## 0.14.2 - 2026-12-29 13:26:26Z

### 🚀 Features

- *(client)* Additional headers for every request

### ⚙️ Miscellaneous Tasks

- *(dependencies)* Update dependencies

## 0.14.1 - 2026-12-28 14:03:22Z

### ⚙️ Miscellaneous Tasks

- *(dependencies)* Update thiserror, tokio and tracing

## 0.14.0 - 2026-12-14 15:56:11Z

### 🐛 Bug Fixes

- *(api)* [**breaking**] Impersonate users by login instead of id

## 0.13.7 - 2026-12-14 15:25:10Z

### 🚀 Features

- *(issues)* Add UpdateJournal endpoint to edit notes and their privacy

## 0.13.6 - 2026-12-09 09:18:24Z

### 🐛 Bug Fixes

- *(dependencies)* Update serde to 1.0.230

## 0.13.5 - 2026-12-07 15:39:20Z

### 🐛 Bug Fixes

- *(dependencies)* Update serde_json to 1.0.157 (RUSTSEC-2026-0649,
  RUSTSEC-2026-0650)

## 0.13.4 - 2026-12-04 11:28:29Z

### 🐛 Bug Fixes

- *(dependencies)* Update yanked pin-project-lite to 0.2.19

## 0.13.3 - 2026-12-01 11:15:32Z

### 🐛 Bug Fixes

- *(dependencies)* Remove unmaintained chrono (RUSTSEC-2026-0543)

## 0.13.2 - 2026-11-30 11:05:37Z

### 🚀 Features

- *(issues)* Add allowed_statuses to Issue and make is_private public

## 0.13.1 - 2026-11-23 09:35:58Z

### ⚙️ Miscellaneous Tasks

- *(dependencies)* Update dependencies to fix RUSTSEC-2026-0592

## 0.13.0 - 2026-11-18 13:25:04Z

### 🚀 Features

- *(api)* Support Redmine 7.0 while staying compatible with 6.x

### 📚 Documentation

- Document the tested Redmine versions

### 🧪 Testing

- Create test fixtures instead of relying on hard-coded ids
- Declare the Redmine version and manage a local test container

## 0.12.1 - 2026-11-16 15:16:42Z

### ⚙️ Miscellaneous Tasks

- *(dependencies)* Update dependencies

## 0.12.0 - 2026-10-20 17:08:26Z

### 🐛 Bug Fixes

- *(http)* Return Err on Http error status codes in the async client too

## 0.11.9 - 2026-10-20 15:54:17Z

### 🐛 Bug Fixes

- *(issues)* Clear assignee with an empty string in UpdateIssue

## 0.11.8 - 2026-10-20 11:44:30Z

### 🚀 Features

- *(issues)* Allow UpdateIssue to clear fields

## 0.11.7 - 2026-10-20 10:55:54Z

### 🚀 Features

- *(issues)* Add start_date, due_date and done_ratio to create/update

### ⚙️ Miscellaneous Tasks

- *(dependencies)* Update rustls for RUSTSEC-2026-0285 and 0346..0349
- *(dependencies)* Upgrade dependencies

## 0.11.6 - 2026-08-26 07:55:19Z

### 🐛 Bug Fixes

- *(tests)* Hold the ISSUES_LOCK write lock in the attachment tests

### ⚙️ Miscellaneous Tasks

- *(dependencies)* Update dependencies

## 0.11.5 - 2026-06-08 13:03:31Z

### ⚙️ Miscellaneous Tasks

- Align with updated rust-templates lib template
- *(template)* Sync later rust-templates lib improvements
- *(dependencies)* Update dependencies

## 0.11.4 - 2026-04-07 14:46:59Z

### ⚙️ Miscellaneous Tasks

- *(dependencies)* Update dependencies

## 0.11.3 - 2026-03-11 14:35:38Z

### ⚙️ Miscellaneous Tasks

- *(dependencies)* Update dependencies

## 0.11.2 - 2026-02-09 15:31:24Z

### ⚙️ Miscellaneous Tasks

- *(dependencies)* Update dependencies

## 0.11.1 - 2026-01-05 14:58:15Z

### ⚙️ Miscellaneous Tasks

- *(dependencies)* Update dependencies

## 0.11.0 - 2025-11-13 13:49:28Z

### 🚀 Features

- *(projects)* Add projects status filter
- *(issues)* Add child_id filter to issues endpoint
- *(issues)* Add filter for spent_time
- *(issues)* Add other missing issues filters and fix inconsistencies
- *(users)* Add missing filters
- *(time_entries)* Add missing filters
- *(api)* Add getters for redmine_url to Redmine and RedmineAsync
- *(error)* Log error bodies on 4xx or 5xx response codes
- *(tests)* Add modules and a role to with_project test helper
- *(issue_categories)* Add missing reassignment on deletion parameters
- *(news)* Implement endpoints for get, create, update, delete
- *(trackers)* Handle enabled_standard_fields
- *(wiki_pages)* Add missing wiki page endpoints and fields
- *(files)* Add missing attachments, files and uploads functionality
- *(enumerations)* Add missing is_active field
- *(queries)* Add missing query fields
- *(my_account)* Add missing functionality for my_account
- *(groups)* Add missing fields in groups endpoints
- *(custom_fields)* Add custom fields support to more endpoints

### 🐛 Bug Fixes

- *(users)* Turn user status into an enum and fix user status filter
- *(issue_relations)* Rename issue_id to issue_from_id for clarify
- *(project_memberships)* Allow specifying multiple user ids on create

### 📚 Documentation

- *(issues)* Fix doc for Cf change
- *(wiki_pages)* Add some comments about strange projects without wiki
- *(inconsistencies)* Document inconsistencies between Redmine and this crate

### 🧪 Testing

- *(issue_statuses)* Test for IssueStatusEssentials from IssueStatus
- *(trackers)* Test for TrackerEssentials from Tracker

### ⚙️ Miscellaneous Tasks

- *(dependencies)* Add dependencies and remove INCONSISTENCIES.md

## 0.10.0 - 2025-11-10 14:13:22Z

### 🐛 Bug Fixes

- *(issues)* Fix the created_on, updated_on, start_date and due_date filters

### 💼 Other

- *(release)* Actually perform pushes in release.sh instead of just echoing them

## 0.9.2 - 2025-11-10 11:53:30Z

### 🐛 Bug Fixes

- *(issues)* Fix updated_on format (remove fractional seconds)

## 0.9.1 - 2025-11-07 12:17:32Z

### 🚀 Features

- *(changesets)* Add fields to IssueChangesets

### 🐛 Bug Fixes

- *(changesets)* Fix serialization of IssueInclude

### 💼 Other

- *(release)* Replace hand-written line-break algorithm with rumdl

## 0.9.0 - 2025-11-06 13:28:39Z

### 🚀 Features

- *(wiki)* Add read-only parts of wiki page API
- *(wiki)* Add create/update and delete endpoints for wiki pages

### 🐛 Bug Fixes

- *(http)* Actually return Err on Http error status codes
- *(traits)* Fix the unimplemented_on message to take ignore_response_body into
  account
- *(test)* Fix the update project membership test

### 💼 Other

- *(release)* Add shell script to create a release

### ⚙️ Miscellaneous Tasks

- *(changelog)* Add git-cliff config file for CHANGELOG.md

## 0.8.0

change Rust edition to 2024
add Iterator/Stream interface
to avoid loading large results completely into memory
update dependencies

## 0.7.6

update dependencies

## 0.7.5

update dependencies

## 0.7.4

update dependencies
fix test locking and some other minor test issues

## 0.7.3

forgot to make thumbnail\_url public

## 0.7.2

update dependencies
fix clippy lint uninlined\_format\_args
fix some completeness test failures
thumbnail\_url in attachments
editable in custom\_fields
updated\_on and updated\_by in journal entries
skip serializing total\_estimated\_hours if it is None

## 0.7.1

re-export reqwest so users can construct clients with the correct reqwest
version

## 0.7.0

update dependencies
add extra parameter to new/from\_env to allow users to pass in a reqwest::Client
or reqwest::blocking::Client configured according to their needs, remove
rustls-tls feature since the user can just use their own dependency on reqwest
to configure the features

## 0.6.0

add new trait NoPagination that guards the use of the unpaginated API
so the user is forced to use the paginated API functions for endpoints that
do require pagination to return all results

update dependencies

## 0.5.6

minimize reqwest features to allow user of the library to decide if they want
to use openssl, rustls, http2,... without this library forcing a choice via
its use of the default features

## 0.5.5

update dependencies

## 0.5.4

update dependencies

## 0.5.3

update dependencies

## 0.5.2

update dependencies

## 0.5.1

update dependencies

## 0.5.0

add missing values for ProjectIncludes and ProjectsIncludes
some more fixes to missing fields in other data types

## 0.4.2

fix visibility on redmine\_api::api::issues::CustomField fields

## 0.4.1

update dependencies

## 0.4.0

add missing Clone instances all over
update dependencies

## 0.3.0

add async support (not very well tested yet)
replace parking\_lot lock in tests with tokio one since the parking\_lot one
does not work with the async tests

## 0.2.9

update dependencies
fix visibility in RoleEssentials (fields were private)

## 0.2.8

update dependencies

## 0.2.7

update dependencies
replace derivative (unmaintained) with derive\_more

## 0.2.6

update dependencies

## 0.2.5

update dependencies

## 0.2.4

upgrade dependencies
update deny.toml to new format

## 0.2.3

upgrade dependencies

## 0.2.2

upgrade dependencies

## 0.2.1

upgrade dependencies

## 0.2.0

upgrade dependencies including some incompatible ones

## 0.1.10

Some extra Clone implementations
Custom fields in time entries

## 0.1.9

Fix SPDX license expression
Replace dotenv (unmaintained) with dotenvy
Update dependencies

## 0.1.8

make issues custom_fields optional

## 0.1.7

optional rustls support contributed by Alexander Yekimov <av.yekimov@yandex.ru>
fix clippy lints about unused lifetimes in impl blocks
add IssueStatusEssentials field is_closed which seems to be included in recent
Redmine versions

## 0.1.6

Fix missing `#[builder(default)]` on GetUser id field

## 0.1.5

Add From implementations for shared references for all existing From
implementations

## 0.1.4

Add From implementations for the Essentials types from the respective full types
where possible

## 0.1.3

Fix typo in TimeEntryActivity
Fix typos in comments

## 0.1.2

Make fields in TrackerEssentials public

## 0.1.1

SortByColumn in descending direction for issues should use :desc instead of
:rev keyword

Add some docs Errors sections

Add some must_use attributes to methods where that made sense (mostly the
builder() methods)

## 0.1.0

Initial Release
