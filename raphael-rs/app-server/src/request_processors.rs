use crate::bespoke_event_handling::apply_bespoke_event_handling;
use crate::bespoke_event_handling::maybe_emit_hook_prompt_item_completed;
use crate::command_exec::CommandExecManager;
use crate::command_exec::StartCommandExecParams;
use crate::config_manager::ConfigManager;
use crate::error_code::INPUT_TOO_LARGE_ERROR_CODE;
use crate::error_code::invalid_params;
use crate::models::supported_models;
use crate::outgoing_message::ConnectionId;
use crate::outgoing_message::ConnectionRequestId;
use crate::outgoing_message::OutgoingMessageSender;
use crate::outgoing_message::RequestContext;
use crate::outgoing_message::ThreadScopedOutgoingMessageSender;
use crate::skills_watcher::SkillsWatcher;
use crate::thread_status::ThreadWatchManager;
use crate::thread_status::resolve_thread_status;
use chrono::Duration as ChronoDuration;
use chrono::SecondsFormat;
use raphael_analytics::AnalyticsEventsClient;
use raphael_analytics::AnalyticsJsonRpcError;
use raphael_analytics::InputError;
use raphael_analytics::TurnSteerRequestError;
use raphael_app_server_protocol::Account;
use raphael_app_server_protocol::AccountLoginCompletedNotification;
use raphael_app_server_protocol::AccountTokenUsageDailyBucket;
use raphael_app_server_protocol::AccountTokenUsageSummary;
use raphael_app_server_protocol::AccountUpdatedNotification;
use raphael_app_server_protocol::AddCreditsNudgeCreditType;
use raphael_app_server_protocol::AddCreditsNudgeEmailStatus;
use raphael_app_server_protocol::AdditionalContextEntry;
use raphael_app_server_protocol::AdditionalContextKind;
use raphael_app_server_protocol::AppListUpdatedNotification;
use raphael_app_server_protocol::AppSummary;
use raphael_app_server_protocol::AppTemplateSummary;
use raphael_app_server_protocol::AppTemplateUnavailableReason;
use raphael_app_server_protocol::AppsListParams;
use raphael_app_server_protocol::AppsListResponse;
use raphael_app_server_protocol::AskForApproval;
use raphael_app_server_protocol::AuthMode;
use raphael_app_server_protocol::CancelLoginAccountParams;
use raphael_app_server_protocol::CancelLoginAccountResponse;
use raphael_app_server_protocol::CancelLoginAccountStatus;
use raphael_app_server_protocol::ClientInfo;
use raphael_app_server_protocol::ClientRequest;
use raphael_app_server_protocol::ClientResponsePayload;
use raphael_app_server_protocol::RaphaelErrorInfo;
use raphael_app_server_protocol::CollaborationModeListParams;
use raphael_app_server_protocol::CollaborationModeListResponse;
use raphael_app_server_protocol::CommandExecParams;
use raphael_app_server_protocol::CommandExecResizeParams;
use raphael_app_server_protocol::CommandExecTerminateParams;
use raphael_app_server_protocol::CommandExecWriteParams;
use raphael_app_server_protocol::ConfigWarningNotification;
use raphael_app_server_protocol::ConsumeAccountRateLimitResetCreditOutcome;
use raphael_app_server_protocol::ConsumeAccountRateLimitResetCreditParams;
use raphael_app_server_protocol::ConsumeAccountRateLimitResetCreditResponse;
use raphael_app_server_protocol::ConversationGitInfo;
use raphael_app_server_protocol::ConversationSummary;
use raphael_app_server_protocol::DeprecationNoticeNotification;
use raphael_app_server_protocol::DynamicToolFunctionSpec;
use raphael_app_server_protocol::DynamicToolNamespaceTool;
use raphael_app_server_protocol::DynamicToolSpec;
use raphael_app_server_protocol::EnvironmentAddParams;
use raphael_app_server_protocol::EnvironmentAddResponse;
use raphael_app_server_protocol::EnvironmentInfoParams;
use raphael_app_server_protocol::EnvironmentInfoResponse;
use raphael_app_server_protocol::EnvironmentShellInfo;
use raphael_app_server_protocol::ExperimentalFeature as ApiExperimentalFeature;
use raphael_app_server_protocol::ExperimentalFeatureListParams;
use raphael_app_server_protocol::ExperimentalFeatureListResponse;
use raphael_app_server_protocol::ExperimentalFeatureStage as ApiExperimentalFeatureStage;
use raphael_app_server_protocol::FeedbackUploadParams;
use raphael_app_server_protocol::FeedbackUploadResponse;
use raphael_app_server_protocol::GetAccountParams;
use raphael_app_server_protocol::GetAccountRateLimitsResponse;
use raphael_app_server_protocol::GetAccountResponse;
use raphael_app_server_protocol::GetAccountTokenUsageResponse;
use raphael_app_server_protocol::GetAuthStatusParams;
use raphael_app_server_protocol::GetAuthStatusResponse;
use raphael_app_server_protocol::GetConversationSummaryParams;
use raphael_app_server_protocol::GetConversationSummaryResponse;
use raphael_app_server_protocol::GetWorkspaceMessagesResponse;
use raphael_app_server_protocol::GitDiffToRemoteParams;
use raphael_app_server_protocol::GitDiffToRemoteResponse;
use raphael_app_server_protocol::GitInfo as ApiGitInfo;
use raphael_app_server_protocol::HookMetadata;
use raphael_app_server_protocol::HooksListParams;
use raphael_app_server_protocol::HooksListResponse;
use raphael_app_server_protocol::InitializeParams;
use raphael_app_server_protocol::InitializeResponse;
use raphael_app_server_protocol::JSONRPCErrorError;
use raphael_app_server_protocol::ListMcpServerStatusParams;
use raphael_app_server_protocol::ListMcpServerStatusResponse;
use raphael_app_server_protocol::LoginAccountParams;
use raphael_app_server_protocol::LoginAccountResponse;
use raphael_app_server_protocol::LoginApiKeyParams;
use raphael_app_server_protocol::LogoutAccountResponse;
use raphael_app_server_protocol::MarketplaceAddParams;
use raphael_app_server_protocol::MarketplaceAddResponse;
use raphael_app_server_protocol::MarketplaceInterface;
use raphael_app_server_protocol::MarketplaceRemoveParams;
use raphael_app_server_protocol::MarketplaceRemoveResponse;
use raphael_app_server_protocol::MarketplaceUpgradeErrorInfo;
use raphael_app_server_protocol::MarketplaceUpgradeParams;
use raphael_app_server_protocol::MarketplaceUpgradeResponse;
use raphael_app_server_protocol::McpResourceReadParams;
use raphael_app_server_protocol::McpResourceReadResponse;
use raphael_app_server_protocol::McpServerOauthLoginCompletedNotification;
use raphael_app_server_protocol::McpServerOauthLoginParams;
use raphael_app_server_protocol::McpServerOauthLoginResponse;
use raphael_app_server_protocol::McpServerRefreshResponse;
use raphael_app_server_protocol::McpServerStatus;
use raphael_app_server_protocol::McpServerStatusDetail;
use raphael_app_server_protocol::McpServerToolCallParams;
use raphael_app_server_protocol::McpServerToolCallResponse;
use raphael_app_server_protocol::MemoryResetResponse;
use raphael_app_server_protocol::MockExperimentalMethodParams;
use raphael_app_server_protocol::MockExperimentalMethodResponse;
use raphael_app_server_protocol::ModelListParams;
use raphael_app_server_protocol::ModelListResponse;
use raphael_app_server_protocol::PermissionProfileListParams;
use raphael_app_server_protocol::PermissionProfileListResponse;
use raphael_app_server_protocol::PermissionProfileSummary;
use raphael_app_server_protocol::PluginDetail;
use raphael_app_server_protocol::PluginInstallParams;
use raphael_app_server_protocol::PluginInstallResponse;
use raphael_app_server_protocol::PluginInstalledParams;
use raphael_app_server_protocol::PluginInstalledResponse;
use raphael_app_server_protocol::PluginInterface;
use raphael_app_server_protocol::PluginListMarketplaceKind;
use raphael_app_server_protocol::PluginListParams;
use raphael_app_server_protocol::PluginListResponse;
use raphael_app_server_protocol::PluginMarketplaceEntry;
use raphael_app_server_protocol::PluginReadParams;
use raphael_app_server_protocol::PluginReadResponse;
use raphael_app_server_protocol::PluginShareCheckoutParams;
use raphael_app_server_protocol::PluginShareCheckoutResponse;
use raphael_app_server_protocol::PluginShareContext;
use raphael_app_server_protocol::PluginShareDeleteParams;
use raphael_app_server_protocol::PluginShareDeleteResponse;
use raphael_app_server_protocol::PluginShareDiscoverability;
use raphael_app_server_protocol::PluginShareListItem;
use raphael_app_server_protocol::PluginShareListParams;
use raphael_app_server_protocol::PluginShareListResponse;
use raphael_app_server_protocol::PluginSharePrincipal;
use raphael_app_server_protocol::PluginSharePrincipalType;
use raphael_app_server_protocol::PluginShareSaveParams;
use raphael_app_server_protocol::PluginShareSaveResponse;
use raphael_app_server_protocol::PluginShareTarget;
use raphael_app_server_protocol::PluginShareUpdateDiscoverability;
use raphael_app_server_protocol::PluginShareUpdateTargetsParams;
use raphael_app_server_protocol::PluginShareUpdateTargetsResponse;
use raphael_app_server_protocol::PluginSkillReadParams;
use raphael_app_server_protocol::PluginSkillReadResponse;
use raphael_app_server_protocol::PluginSource;
use raphael_app_server_protocol::PluginSummary;
use raphael_app_server_protocol::PluginUninstallParams;
use raphael_app_server_protocol::PluginUninstallResponse;
use raphael_app_server_protocol::RateLimitResetCreditsSummary;
use raphael_app_server_protocol::RequestId;
use raphael_app_server_protocol::ReviewDelivery as ApiReviewDelivery;
use raphael_app_server_protocol::ReviewStartParams;
use raphael_app_server_protocol::ReviewStartResponse;
use raphael_app_server_protocol::ReviewTarget as ApiReviewTarget;
use raphael_app_server_protocol::SandboxMode;
use raphael_app_server_protocol::SendAddCreditsNudgeEmailParams;
use raphael_app_server_protocol::SendAddCreditsNudgeEmailResponse;
use raphael_app_server_protocol::ServerNotification;
use raphael_app_server_protocol::ServerRequestResolvedNotification;
use raphael_app_server_protocol::SkillSummary;
use raphael_app_server_protocol::SkillsConfigWriteParams;
use raphael_app_server_protocol::SkillsConfigWriteResponse;
use raphael_app_server_protocol::SkillsExtraRootsSetParams;
use raphael_app_server_protocol::SkillsExtraRootsSetResponse;
use raphael_app_server_protocol::SkillsListParams;
use raphael_app_server_protocol::SkillsListResponse;
use raphael_app_server_protocol::SortDirection;
use raphael_app_server_protocol::Thread;
use raphael_app_server_protocol::ThreadApproveGuardianDeniedActionParams;
use raphael_app_server_protocol::ThreadApproveGuardianDeniedActionResponse;
use raphael_app_server_protocol::ThreadArchiveParams;
use raphael_app_server_protocol::ThreadArchiveResponse;
use raphael_app_server_protocol::ThreadArchivedNotification;
use raphael_app_server_protocol::ThreadBackgroundTerminal;
use raphael_app_server_protocol::ThreadBackgroundTerminalsCleanParams;
use raphael_app_server_protocol::ThreadBackgroundTerminalsCleanResponse;
use raphael_app_server_protocol::ThreadBackgroundTerminalsListParams;
use raphael_app_server_protocol::ThreadBackgroundTerminalsListResponse;
use raphael_app_server_protocol::ThreadBackgroundTerminalsTerminateParams;
use raphael_app_server_protocol::ThreadBackgroundTerminalsTerminateResponse;
use raphael_app_server_protocol::ThreadClosedNotification;
use raphael_app_server_protocol::ThreadCompactStartParams;
use raphael_app_server_protocol::ThreadCompactStartResponse;
use raphael_app_server_protocol::ThreadDecrementElicitationParams;
use raphael_app_server_protocol::ThreadDecrementElicitationResponse;
use raphael_app_server_protocol::ThreadDeleteParams;
use raphael_app_server_protocol::ThreadDeleteResponse;
use raphael_app_server_protocol::ThreadDeletedNotification;
use raphael_app_server_protocol::ThreadForkParams;
use raphael_app_server_protocol::ThreadForkResponse;
use raphael_app_server_protocol::ThreadGoal;
use raphael_app_server_protocol::ThreadGoalClearParams;
use raphael_app_server_protocol::ThreadGoalClearResponse;
use raphael_app_server_protocol::ThreadGoalClearedNotification;
use raphael_app_server_protocol::ThreadGoalGetParams;
use raphael_app_server_protocol::ThreadGoalGetResponse;
use raphael_app_server_protocol::ThreadGoalSetParams;
use raphael_app_server_protocol::ThreadGoalSetResponse;
use raphael_app_server_protocol::ThreadGoalStatus;
use raphael_app_server_protocol::ThreadGoalUpdatedNotification;
use raphael_app_server_protocol::ThreadHistoryBuilder;
#[cfg(test)]
use raphael_app_server_protocol::ThreadHistoryMode;
use raphael_app_server_protocol::ThreadIncrementElicitationParams;
use raphael_app_server_protocol::ThreadIncrementElicitationResponse;
use raphael_app_server_protocol::ThreadInjectItemsParams;
use raphael_app_server_protocol::ThreadInjectItemsResponse;
use raphael_app_server_protocol::ThreadItem;
use raphael_app_server_protocol::ThreadItemsListParams;
use raphael_app_server_protocol::ThreadItemsListResponse;
use raphael_app_server_protocol::ThreadListCwdFilter;
use raphael_app_server_protocol::ThreadListParams;
use raphael_app_server_protocol::ThreadListResponse;
use raphael_app_server_protocol::ThreadLoadedListParams;
use raphael_app_server_protocol::ThreadLoadedListResponse;
use raphael_app_server_protocol::ThreadMemoryModeSetParams;
use raphael_app_server_protocol::ThreadMemoryModeSetResponse;
use raphael_app_server_protocol::ThreadMetadataGitInfoUpdateParams;
use raphael_app_server_protocol::ThreadMetadataUpdateParams;
use raphael_app_server_protocol::ThreadMetadataUpdateResponse;
use raphael_app_server_protocol::ThreadNameUpdatedNotification;
use raphael_app_server_protocol::ThreadReadParams;
use raphael_app_server_protocol::ThreadReadResponse;
use raphael_app_server_protocol::ThreadRealtimeAppendAudioParams;
use raphael_app_server_protocol::ThreadRealtimeAppendAudioResponse;
use raphael_app_server_protocol::ThreadRealtimeAppendSpeechParams;
use raphael_app_server_protocol::ThreadRealtimeAppendSpeechResponse;
use raphael_app_server_protocol::ThreadRealtimeAppendTextParams;
use raphael_app_server_protocol::ThreadRealtimeAppendTextResponse;
use raphael_app_server_protocol::ThreadRealtimeListVoicesResponse;
use raphael_app_server_protocol::ThreadRealtimeStartParams;
use raphael_app_server_protocol::ThreadRealtimeStartResponse;
use raphael_app_server_protocol::ThreadRealtimeStartTransport;
use raphael_app_server_protocol::ThreadRealtimeStopParams;
use raphael_app_server_protocol::ThreadRealtimeStopResponse;
use raphael_app_server_protocol::ThreadResumeInitialTurnsPageParams;
use raphael_app_server_protocol::ThreadResumeParams;
use raphael_app_server_protocol::ThreadResumeResponse;
use raphael_app_server_protocol::ThreadRollbackParams;
use raphael_app_server_protocol::ThreadSearchParams;
use raphael_app_server_protocol::ThreadSearchResponse;
use raphael_app_server_protocol::ThreadSearchResult;
use raphael_app_server_protocol::ThreadSetNameParams;
use raphael_app_server_protocol::ThreadSetNameResponse;
use raphael_app_server_protocol::ThreadSettings;
use raphael_app_server_protocol::ThreadSettingsUpdateParams;
use raphael_app_server_protocol::ThreadSettingsUpdateResponse;
use raphael_app_server_protocol::ThreadShellCommandParams;
use raphael_app_server_protocol::ThreadShellCommandResponse;
use raphael_app_server_protocol::ThreadSortKey;
use raphael_app_server_protocol::ThreadSourceKind;
use raphael_app_server_protocol::ThreadStartParams;
use raphael_app_server_protocol::ThreadStartResponse;
use raphael_app_server_protocol::ThreadStartedNotification;
use raphael_app_server_protocol::ThreadStatus;
use raphael_app_server_protocol::ThreadTurnsListParams;
use raphael_app_server_protocol::ThreadTurnsListResponse;
use raphael_app_server_protocol::ThreadUnarchiveParams;
use raphael_app_server_protocol::ThreadUnarchiveResponse;
use raphael_app_server_protocol::ThreadUnarchivedNotification;
use raphael_app_server_protocol::ThreadUnsubscribeParams;
use raphael_app_server_protocol::ThreadUnsubscribeResponse;
use raphael_app_server_protocol::ThreadUnsubscribeStatus;
use raphael_app_server_protocol::Turn;
use raphael_app_server_protocol::TurnEnvironmentParams;
use raphael_app_server_protocol::TurnError;
use raphael_app_server_protocol::TurnInterruptParams;
use raphael_app_server_protocol::TurnInterruptResponse;
use raphael_app_server_protocol::TurnItemsView;
use raphael_app_server_protocol::TurnStartParams;
use raphael_app_server_protocol::TurnStartResponse;
use raphael_app_server_protocol::TurnStatus;
use raphael_app_server_protocol::TurnSteerParams;
use raphael_app_server_protocol::TurnSteerResponse;
use raphael_app_server_protocol::UserInput as V2UserInput;
use raphael_app_server_protocol::WindowsSandboxReadiness;
use raphael_app_server_protocol::WindowsSandboxReadinessResponse;
use raphael_app_server_protocol::WindowsSandboxSetupCompletedNotification;
use raphael_app_server_protocol::WindowsSandboxSetupMode;
use raphael_app_server_protocol::WindowsSandboxSetupStartParams;
use raphael_app_server_protocol::WindowsSandboxSetupStartResponse;
use raphael_app_server_protocol::WorkspaceMessage;
use raphael_app_server_protocol::WorkspaceMessageType;
use raphael_arg0::Arg0DispatchPaths;
use raphael_backend_client::AddCreditsNudgeCreditType as BackendAddCreditsNudgeCreditType;
use raphael_backend_client::Client as BackendClient;
use raphael_backend_client::RaphaelWorkspaceMessage as BackendWorkspaceMessage;
use raphael_backend_client::RaphaelWorkspaceMessageType as BackendWorkspaceMessageType;
use raphael_backend_client::RaphaelWorkspaceMessagesResponse as BackendWorkspaceMessagesResponse;
use raphael_backend_client::ConsumeRateLimitResetCreditCode as BackendConsumeRateLimitResetCreditCode;
use raphael_backend_client::RequestError as BackendRequestError;
use raphael_backend_client::TokenUsageProfile;
use raphael_chatgpt::connectors;
use raphael_chatgpt::workspace_settings;
use raphael_config::CloudConfigBundleLoadError;
use raphael_config::CloudConfigBundleLoadErrorCode;
use raphael_config::ConfigLayerStack;
use raphael_config::loader::project_trust_key;
use raphael_config::types::McpServerTransportConfig;
use raphael_connectors::AppInfo;
use raphael_core::RaphaelThread;
use raphael_core::RaphaelThreadSettingsOverrides;
use raphael_core::ForkSnapshot;
use raphael_core::McpManager;
use raphael_core::NewThread;
#[cfg(test)]
use raphael_core::SessionMeta;
use raphael_core::StartThreadOptions;
use raphael_core::SteerInputError;
use raphael_core::ThreadConfigSnapshot;
use raphael_core::ThreadManager;
use raphael_core::config::Config;
use raphael_core::config::ConfigOverrides;
use raphael_core::config::NetworkProxyAuditMetadata;
use raphael_core::config::edit::ConfigEdit;
use raphael_core::config::edit::ConfigEditsBuilder;
use raphael_core::connectors::AccessibleConnectorsStatus;
use raphael_core::exec::ExecCapturePolicy;
use raphael_core::exec::ExecExpiration;
use raphael_core::exec::ExecParams;
use raphael_core::exec_env::create_env;
use raphael_core::path_utils;
#[cfg(test)]
use raphael_core::read_head_for_summary;
use raphael_core::sandboxing::SandboxPermissions;
use raphael_core::truncate_rollout_after_turn_id;
use raphael_core::windows_sandbox::WindowsSandboxLevelExt;
use raphael_core::windows_sandbox::WindowsSandboxSetupMode as CoreWindowsSandboxSetupMode;
use raphael_core::windows_sandbox::WindowsSandboxSetupRequest;
use raphael_core::windows_sandbox::sandbox_setup_is_complete;
use raphael_core_plugins::PluginInstallError as CorePluginInstallError;
use raphael_core_plugins::PluginInstallRequest;
use raphael_core_plugins::PluginReadRequest;
use raphael_core_plugins::PluginUninstallError as CorePluginUninstallError;
use raphael_core_plugins::PluginsManager;
use raphael_core_plugins::loader::load_plugin_apps;
use raphael_core_plugins::loader::load_plugin_mcp_servers;
use raphael_core_plugins::manifest::PluginManifestInterface;
use raphael_core_plugins::marketplace::MarketplaceError;
use raphael_core_plugins::marketplace::MarketplacePluginSource;
use raphael_core_plugins::marketplace_add::MarketplaceAddError;
use raphael_core_plugins::marketplace_add::MarketplaceAddRequest;
use raphael_core_plugins::marketplace_add::add_marketplace as add_marketplace_to_raphael_home;
use raphael_core_plugins::marketplace_remove::MarketplaceRemoveError;
use raphael_core_plugins::marketplace_remove::MarketplaceRemoveRequest as CoreMarketplaceRemoveRequest;
use raphael_core_plugins::marketplace_remove::remove_marketplace;
use raphael_core_plugins::remote::RemoteMarketplace;
use raphael_core_plugins::remote::RemoteMarketplaceSource;
use raphael_core_plugins::remote::RemotePluginCatalogError;
use raphael_core_plugins::remote::RemotePluginDetail as RemoteCatalogPluginDetail;
use raphael_core_plugins::remote::RemotePluginServiceConfig;
use raphael_core_plugins::remote::RemotePluginShareContext as RemoteCatalogPluginShareContext;
use raphael_core_plugins::remote::RemotePluginShareSummary as RemoteCatalogPluginShareSummary;
use raphael_core_plugins::remote::RemotePluginSummary as RemoteCatalogPluginSummary;
use raphael_exec_server::EnvironmentManager;
use raphael_exec_server::LOCAL_ENVIRONMENT_ID;
use raphael_exec_server::LOCAL_FS;
use raphael_features::FEATURES;
use raphael_features::Feature;
use raphael_features::Stage;
use raphael_feedback::RaphaelFeedback;
use raphael_feedback::FeedbackAttachmentPath;
use raphael_feedback::FeedbackUploadOptions;
use raphael_git_utils::git_diff_to_remote;
use raphael_git_utils::resolve_root_git_project_for_trust;
use raphael_login::AuthManager;
use raphael_login::RaphaelAuth;
use raphael_login::ServerOptions as LoginServerOptions;
use raphael_login::ShutdownHandle;
use raphael_login::auth::login_with_chatgpt_auth_tokens;
use raphael_login::complete_device_code_login;
use raphael_login::login_with_api_key;
use raphael_login::oauth_client_id;
use raphael_login::request_device_code;
use raphael_login::run_login_server;
use raphael_mcp::McpRuntimeContext;
use raphael_mcp::McpServerStatusSnapshot;
use raphael_mcp::McpSnapshotDetail;
use raphael_mcp::collect_mcp_server_status_snapshot_with_detail;
use raphael_mcp::discover_supported_scopes_with_http_client;
use raphael_mcp::read_mcp_resource as read_mcp_resource_without_thread;
use raphael_mcp::resolve_oauth_scopes;
use raphael_memories_write::clear_memory_roots_contents;
use raphael_model_provider::create_model_provider;
use raphael_models_manager::collaboration_mode_presets::builtin_collaboration_mode_presets;
use raphael_protocol::ThreadId;
use raphael_protocol::config_types::CollaborationMode;
use raphael_protocol::config_types::ForcedLoginMethod;
use raphael_protocol::config_types::Personality;
use raphael_protocol::config_types::ReasoningSummary;
use raphael_protocol::config_types::TrustLevel;
use raphael_protocol::config_types::WindowsSandboxLevel;
use raphael_protocol::error::RaphaelErr;
use raphael_protocol::error::Result as RaphaelResult;
#[cfg(test)]
use raphael_protocol::items::TurnItem;
use raphael_protocol::models::ResponseItem;
use raphael_protocol::openai_models::ReasoningEffort;
#[cfg(test)]
use raphael_protocol::permissions::FileSystemSandboxPolicy;
use raphael_protocol::protocol::AgentStatus;
use raphael_protocol::protocol::ConversationAudioParams;
use raphael_protocol::protocol::ConversationSpeechParams;
use raphael_protocol::protocol::ConversationStartParams;
use raphael_protocol::protocol::ConversationStartTransport;
use raphael_protocol::protocol::ConversationTextParams;
use raphael_protocol::protocol::EventMsg;
#[cfg(test)]
use raphael_protocol::protocol::GitInfo as CoreGitInfo;
use raphael_protocol::protocol::InitialHistory;
use raphael_protocol::protocol::McpAuthStatus as CoreMcpAuthStatus;
use raphael_protocol::protocol::Op;
use raphael_protocol::protocol::RealtimeVoicesList;
use raphael_protocol::protocol::ResumedHistory;
use raphael_protocol::protocol::ReviewDelivery as CoreReviewDelivery;
use raphael_protocol::protocol::ReviewRequest;
use raphael_protocol::protocol::ReviewTarget as CoreReviewTarget;
use raphael_protocol::protocol::RolloutItem;
use raphael_protocol::protocol::SessionConfiguredEvent;
#[cfg(test)]
use raphael_protocol::protocol::SessionMetaLine;
use raphael_protocol::protocol::TurnEnvironmentSelection;
use raphael_protocol::protocol::TurnEnvironmentSelections;
use raphael_protocol::protocol::USER_MESSAGE_BEGIN;
use raphael_protocol::protocol::W3cTraceContext;
use raphael_protocol::user_input::MAX_USER_INPUT_TEXT_CHARS;
use raphael_protocol::user_input::UserInput as CoreInputItem;
use raphael_rmcp_client::perform_oauth_login_return_url_with_http_client;
use raphael_rollout::is_persisted_rollout_item;
use raphael_rollout::state_db::StateDbHandle;
use raphael_rollout::state_db::reconcile_rollout;
use raphael_state::ThreadMetadata;
use raphael_state::log_db::LogDbLayer;
use raphael_thread_store::ArchiveThreadParams as StoreArchiveThreadParams;
use raphael_thread_store::DeleteThreadParams as StoreDeleteThreadParams;
use raphael_thread_store::GitInfoPatch as StoreGitInfoPatch;
use raphael_thread_store::ListItemsParams as StoreListItemsParams;
use raphael_thread_store::ListThreadsParams as StoreListThreadsParams;
use raphael_thread_store::LocalThreadStore;
use raphael_thread_store::ReadThreadByRolloutPathParams as StoreReadThreadByRolloutPathParams;
use raphael_thread_store::ReadThreadParams as StoreReadThreadParams;
use raphael_thread_store::SearchThreadsParams as StoreSearchThreadsParams;
use raphael_thread_store::SortDirection as StoreSortDirection;
use raphael_thread_store::StoredThread;
use raphael_thread_store::ThreadMetadataPatch as StoreThreadMetadataPatch;
use raphael_thread_store::ThreadRelationFilter as StoreThreadRelationFilter;
use raphael_thread_store::ThreadSortKey as StoreThreadSortKey;
use raphael_thread_store::ThreadStore;
use raphael_thread_store::ThreadStoreError;
use raphael_utils_absolute_path::AbsolutePathBuf;
use raphael_utils_pty::DEFAULT_OUTPUT_BYTES_CAP;
use std::collections::BTreeMap;
use std::collections::HashMap;
use std::collections::HashSet;
use std::io::Error as IoError;
use std::path::Path;
use std::path::PathBuf;
use std::result::Result;
use std::sync::Arc;
use std::time::Duration;
use std::time::Instant;
use tokio::sync::Mutex;
use tokio::sync::Semaphore;
use tokio::sync::SemaphorePermit;
use tokio::sync::broadcast;
use tokio::sync::oneshot;
use tokio::sync::watch;
use tokio_util::sync::CancellationToken;
use tokio_util::sync::DropGuard;
use tokio_util::task::TaskTracker;
use toml::Value as TomlValue;
use tracing::Instrument;
use tracing::error;
use tracing::info;
use tracing::warn;
use uuid::Uuid;

#[cfg(test)]
use raphael_app_server_protocol::ServerRequest;

mod account_processor;
mod apps_processor;
mod catalog_processor;
mod command_exec_processor;
mod config_processor;
mod environment_processor;
mod external_agent_config_processor;
mod external_agent_session_import;
mod feedback_doctor_report;
mod feedback_processor;
mod fs_processor;
mod git_processor;
mod initialize_processor;
mod marketplace_processor;
mod mcp_processor;
mod plugins;
mod process_exec_processor;
mod remote_control_processor;
mod search;
mod thread_processor;
mod token_usage_replay;
mod turn_processor;
mod windows_sandbox_processor;

pub(crate) use account_processor::AccountRequestProcessor;
pub(crate) use apps_processor::AppsRequestProcessor;
pub(crate) use catalog_processor::CatalogRequestProcessor;
pub(crate) use command_exec_processor::CommandExecRequestProcessor;
pub(crate) use config_processor::ConfigRequestProcessor;
pub(crate) use environment_processor::EnvironmentRequestProcessor;
pub(crate) use external_agent_config_processor::ExternalAgentConfigRequestProcessor;
pub(crate) use external_agent_config_processor::ExternalAgentConfigRequestProcessorArgs;
pub(crate) use feedback_processor::FeedbackRequestProcessor;
pub(crate) use fs_processor::FsRequestProcessor;
pub(crate) use git_processor::GitRequestProcessor;
pub(crate) use initialize_processor::InitializeRequestProcessor;
pub(crate) use marketplace_processor::MarketplaceRequestProcessor;
pub(crate) use mcp_processor::McpRequestProcessor;
pub(crate) use plugins::PluginRequestProcessor;
pub(crate) use process_exec_processor::ProcessExecRequestProcessor;
pub(crate) use remote_control_processor::RemoteControlRequestProcessor;
pub(crate) use search::SearchRequestProcessor;
pub(crate) use thread_goal_processor::ThreadGoalRequestProcessor;
pub(crate) use thread_processor::ThreadRequestProcessor;
pub(crate) use turn_processor::TurnRequestProcessor;
pub(crate) use windows_sandbox_processor::WindowsSandboxRequestProcessor;

use crate::error_code::internal_error;
use crate::error_code::invalid_request;
use crate::filters::compute_source_filters;
use crate::filters::source_kind_matches;
use crate::thread_state::ConnectionCapabilities;
use crate::thread_state::ThreadListenerCommand;
use crate::thread_state::ThreadState;
use crate::thread_state::ThreadStateManager;
use token_usage_replay::latest_token_usage_turn_id_from_rollout_items;
use token_usage_replay::send_thread_token_usage_update_to_connection;

fn resolve_request_cwd(cwd: Option<PathBuf>) -> Result<Option<AbsolutePathBuf>, JSONRPCErrorError> {
    cwd.map(|cwd| {
        AbsolutePathBuf::relative_to_current_dir(path_utils::normalize_for_native_workdir(cwd))
            .map_err(|err| invalid_request(format!("invalid cwd: {err}")))
    })
    .transpose()
}

fn resolve_turn_environment_selections(
    thread_manager: &ThreadManager,
    environments: Option<Vec<TurnEnvironmentParams>>,
) -> Result<Option<Vec<TurnEnvironmentSelection>>, JSONRPCErrorError> {
    let Some(environments) = environments else {
        return Ok(None);
    };
    let mut selections = Vec::with_capacity(environments.len());
    for environment in environments {
        let environment_id = environment.environment_id;
        let cwd = environment
            .cwd
            .to_inferred_path_uri()
            .ok_or_else(|| {
                invalid_request(format!(
                    "invalid cwd for environment `{environment_id}`: path `{}` does not use absolute POSIX or Windows path syntax",
                    environment.cwd
                ))
            })?;
        selections.push(TurnEnvironmentSelection {
            environment_id,
            cwd,
        });
    }
    thread_manager
        .validate_environment_selections(&selections)
        .map_err(environment_selection_error)?;
    Ok(Some(selections))
}

fn resolve_runtime_workspace_roots(workspace_roots: Vec<AbsolutePathBuf>) -> Vec<AbsolutePathBuf> {
    let mut resolved_roots = Vec::new();
    for root in workspace_roots {
        if !resolved_roots.iter().any(|existing| existing == &root) {
            resolved_roots.push(root);
        }
    }
    resolved_roots
}

mod config_errors;
mod request_errors;
mod thread_delete;
mod thread_goal_processor;
mod thread_lifecycle;
mod thread_resume_redaction;
mod thread_summary;

use self::config_errors::*;
use self::request_errors::*;
use self::thread_goal_processor::api_thread_goal_from_state;
use self::thread_lifecycle::*;
use self::thread_resume_redaction::*;
use self::thread_summary::*;

pub(crate) use self::thread_lifecycle::populate_thread_turns_from_history;
pub(crate) use self::thread_processor::thread_from_stored_thread;
#[cfg(test)]
pub(crate) use self::thread_summary::read_summary_from_rollout;
#[cfg(test)]
pub(crate) use self::thread_summary::summary_to_thread;
pub(crate) use self::thread_summary::thread_settings_from_config_snapshot;
pub(crate) use self::thread_summary::thread_settings_from_core_snapshot;

pub(crate) fn build_api_turns_from_rollout_items(items: &[RolloutItem]) -> Vec<Turn> {
    let mut builder = ThreadHistoryBuilder::new();
    for item in items {
        if is_persisted_rollout_item(item) {
            builder.handle_rollout_item(item);
        }
    }
    builder.finish()
}
