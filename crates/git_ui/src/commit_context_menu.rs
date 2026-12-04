use crate::{commit_view::CommitView, git_panel::GitPanel};
use editor::Editor;
use git::Oid;
use gpui::{
    Action, ClipboardItem, DismissEvent, Entity, EventEmitter, FocusHandle, Focusable,
    SharedString, WeakEntity, Window, actions,
};
use i18n::t;
use menu::{Cancel, Confirm};
use project::{GIT_COMMAND_TASK_TAG, git_store::Repository};

use task::{TaskContext, TaskVariables, VariableName};
use ui::{Checkbox, Color, ContextMenu, ContextMenuEntry, IconName, IconPosition, prelude::*};
use workspace::{ModalView, Workspace, notifications::DetachAndPromptErr};

actions!(
    git_graph,
    [
        /// Copies the SHA of the selected commit to the clipboard.
        CopyCommitSha,
        /// Copies a tag from the selected commit to the clipboard.
        CopyCommitTag,
        /// Opens the commit view for the selected commit.
        OpenCommitView,
    ]
);

const COMMIT_TAG_LIST_WIDTH_IN_REMS: Rems = rems(10.);
const CUSTOM_GIT_COMMANDS_DOCS_SLUG: &str = "tasks#custom-git-commands";

pub(crate) struct CommitContextMenuData {
    pub(crate) sha: Oid,
    pub(crate) tag_names: Vec<SharedString>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum CommitContextMenuSource {
    GitGraph,
    GitPanel,
}

pub(crate) fn commit_context_menu(
    commit: CommitContextMenuData,
    source: CommitContextMenuSource,
    ref_name: Option<SharedString>,
    focus_handle: FocusHandle,
    repository: Option<WeakEntity<Repository>>,
    workspace: WeakEntity<Workspace>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<ContextMenu> {
    let sha = commit.sha;
    let sha_short = sha.display_short();
    let git_tasks = git_context_menu_tasks(
        git_task_context(&repository, sha, ref_name.as_deref(), cx),
        &workspace,
        cx,
    );
    let header = match &ref_name {
        Some(ref_name) => t!("Ref {ref_name}", ref_name = ref_name),
        None => t!("Commit {sha}", sha = sha_short),
    };

    ContextMenu::build(window, cx, move |context_menu, _, _| {
        context_menu
            .context(focus_handle)
            .header(header)
            .entry(t!("View Diff"), Some(OpenCommitView.boxed_clone()), {
                let repository = repository.clone();
                let workspace = workspace.clone();
                move |window, cx| {
                    let Some(repository) = repository.clone() else {
                        return;
                    };
                    CommitView::open(
                        sha.to_string(),
                        repository,
                        workspace.clone(),
                        None,
                        None,
                        window,
                        cx,
                    );
                }
            })
            .when_some(
                repository
                    .clone()
                    .filter(|_| source == CommitContextMenuSource::GitGraph),
                |menu, repository| {
                    let workspace = workspace.clone();
                    menu.entry(t!("Cherry-pick"), None, {
                        let repository = repository.clone();
                        let workspace = workspace.clone();
                        move |_window, cx| {
                            crate::merge_into_current_branch(
                                crate::MergeSource::Commit(sha),
                                repository.clone(),
                                workspace.clone(),
                                cx,
                            );
                        }
                    })
                    .entry(t!("Add Tag…"), None, move |window, cx| {
                        let repository = repository.clone();
                        workspace
                            .update(cx, |workspace, cx| {
                                let workspace_handle = cx.weak_entity();
                                workspace.toggle_modal(window, cx, |window, cx| {
                                    CreateTagModal::new(
                                        sha,
                                        repository,
                                        workspace_handle,
                                        window,
                                        cx,
                                    )
                                })
                            })
                            .ok();
                    })
                    .separator()
                },
            )
            .entry(
                t!("Copy SHA"),
                Some(CopyCommitSha.boxed_clone()),
                move |_window, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(sha.to_string()));
                },
            )
            .when_some(ref_name.clone(), |menu, ref_name| {
                menu.entry(t!("Copy Ref Name"), None, move |_window, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(ref_name.to_string()));
                })
            })
            .when(ref_name.is_none(), |menu| {
                menu.map(|menu| {
                    let tag_names = commit.tag_names.clone();
                    let copy_tag_label = t!("Copy Tag");

                    match tag_names.as_slice() {
                        [] => menu.item(
                            ContextMenuEntry::new(copy_tag_label)
                                .action(CopyCommitTag.boxed_clone())
                                .disabled(true),
                        ),
                        [tag_name] => {
                            let tag_name = tag_name.clone();
                            let label = t!("Copy Tag: {tag}", tag = tag_name);
                            menu.entry(
                                label,
                                Some(CopyCommitTag.boxed_clone()),
                                move |_window, cx| {
                                    cx.write_to_clipboard(ClipboardItem::new_string(
                                        tag_name.to_string(),
                                    ));
                                },
                            )
                        }
                        _ => menu.submenu(copy_tag_label, move |menu, _window, _cx| {
                            let mut menu = menu.fixed_width(COMMIT_TAG_LIST_WIDTH_IN_REMS.into());

                            for tag_name in tag_names.clone() {
                                let tag_name_to_copy = tag_name.clone();
                                menu = menu.entry(tag_name, None, move |_window, cx| {
                                    cx.write_to_clipboard(ClipboardItem::new_string(
                                        tag_name_to_copy.to_string(),
                                    ));
                                });
                            }
                            menu
                        }),
                    }
                })
            })
            .when(source == CommitContextMenuSource::GitPanel, |menu| {
                menu.entry(t!("Show in Git Graph"), None, move |window, cx| {
                    window.dispatch_action(
                        Box::new(crate::git_graph::OpenAtCommit {
                            sha: sha.to_string(),
                        }),
                        cx,
                    );
                })
            })
            .map(|mut menu| {
                menu = menu.separator().header(t!("Custom Commands"));

                if git_tasks.is_empty() {
                    return menu.item(
                        ContextMenuEntry::new(t!("Learn More"))
                            .icon(IconName::ArrowUpRight)
                            .icon_color(Color::Muted)
                            .icon_position(IconPosition::End)
                            .handler(|_window, cx| {
                                let docs_url =
                                    release_channel::docs_url(CUSTOM_GIT_COMMANDS_DOCS_SLUG, cx);
                                cx.open_url(&docs_url);
                            }),
                    );
                }

                for (task_source_kind, resolved_task) in git_tasks {
                    let label = resolved_task.display_label().to_string();
                    let workspace = workspace.clone();
                    menu = menu.entry(label, None, move |window, cx| {
                        workspace
                            .update(cx, |workspace, cx| {
                                workspace.schedule_resolved_task(
                                    task_source_kind.clone(),
                                    resolved_task.clone(),
                                    false,
                                    window,
                                    cx,
                                );
                            })
                            .ok();
                    });
                }

                menu
            })
    })
}

struct CreateTagModal {
    sha: Oid,
    repository: WeakEntity<Repository>,
    workspace: WeakEntity<Workspace>,
    editor: Entity<Editor>,
    push: bool,
}

impl CreateTagModal {
    fn new(
        sha: Oid,
        repository: WeakEntity<Repository>,
        workspace: WeakEntity<Workspace>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let editor = cx.new(|cx| {
            let mut editor = Editor::single_line(window, cx);
            editor.set_placeholder_text(&t!("Tag name"), window, cx);
            editor
        });
        Self {
            sha,
            repository,
            workspace,
            editor,
            push: false,
        }
    }

    fn cancel(&mut self, _: &Cancel, _window: &mut Window, cx: &mut Context<Self>) {
        cx.emit(DismissEvent);
    }

    fn confirm(&mut self, _: &Confirm, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.editor.read(cx).text(cx).trim().to_owned();
        if name.is_empty() {
            return;
        }
        let Some(repository) = self.repository.upgrade() else {
            cx.emit(DismissEvent);
            return;
        };
        let create = repository.update(cx, |repository, _| {
            repository.create_tag(name.clone(), self.sha.to_string())
        });
        let push = self.push;
        let workspace = self.workspace.clone();
        cx.spawn_in(window, async move |_, cx| {
            create.await??;
            if push {
                workspace.update_in(cx, |workspace, window, cx| {
                    if let Some(panel) = workspace.panel::<GitPanel>(cx) {
                        panel.update(cx, |panel, cx| {
                            panel.push_tag(repository, name.into(), window, cx)
                        });
                    }
                })?;
            }
            anyhow::Ok(())
        })
        .detach_and_prompt_err(&t!("Failed to create tag"), window, cx, |_, _, _| None);
        cx.emit(DismissEvent);
    }
}

impl EventEmitter<DismissEvent> for CreateTagModal {}
impl ModalView for CreateTagModal {}
impl Focusable for CreateTagModal {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.editor.focus_handle(cx)
    }
}

impl Render for CreateTagModal {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .key_context("CreateTagModal")
            .on_action(cx.listener(Self::cancel))
            .on_action(cx.listener(Self::confirm))
            .elevation_2(cx)
            .w(rems(34.))
            .child(
                h_flex()
                    .px_3()
                    .pt_2()
                    .pb_1()
                    .w_full()
                    .gap_1p5()
                    .child(Icon::new(IconName::Hash).size(IconSize::XSmall))
                    .child(
                        Headline::new(t!("Add Tag ({sha})", sha = self.sha.display_short()))
                            .size(HeadlineSize::XSmall),
                    ),
            )
            .child(div().px_3().w_full().child(self.editor.clone()))
            .child(
                div().px_3().pt_2().pb_3().child(
                    Checkbox::new("push-tag", self.push.into())
                        .label(t!("Push to remote"))
                        .on_click(cx.listener(|this, state: &ToggleState, _, cx| {
                            this.push = state.selected();
                            cx.notify();
                        })),
                ),
            )
    }
}

fn git_task_context(
    repository: &Option<WeakEntity<Repository>>,
    commit_sha: git::Oid,
    ref_name: Option<&str>,
    cx: &App,
) -> Option<TaskContext> {
    let repository_path = repository
        .as_ref()?
        .upgrade()?
        .read(cx)
        .work_directory_abs_path
        .to_path_buf();
    let repository_name = repository_path
        .file_name()
        .and_then(|name| name.to_str())
        .map(ToString::to_string);
    let mut task_variables = TaskVariables::from_iter([
        (VariableName::GitSha, commit_sha.to_string()),
        (VariableName::GitShaShort, commit_sha.display_short()),
        (
            VariableName::GitRepositoryPath,
            repository_path.to_string_lossy().into_owned(),
        ),
    ]);

    if let Some(repository_name) = repository_name {
        task_variables.insert(VariableName::GitRepositoryName, repository_name);
    }
    if let Some(ref_name) = ref_name {
        task_variables.insert(VariableName::GitRef, ref_name.to_string());
    }

    Some(TaskContext {
        cwd: Some(repository_path),
        task_variables,
        ..TaskContext::default()
    })
}

fn git_context_menu_tasks(
    task_context: Option<TaskContext>,
    workspace: &WeakEntity<Workspace>,
    cx: &App,
) -> Vec<(project::TaskSourceKind, task::ResolvedTask)> {
    let Some(task_context) = task_context else {
        return Vec::new();
    };
    let Some(workspace) = workspace.upgrade() else {
        return Vec::new();
    };
    let project = workspace.read(cx).project().clone();
    let task_inventory = project.read_with(cx, |project, cx| {
        project.task_store().read(cx).task_inventory().cloned()
    });
    let Some(task_inventory) = task_inventory else {
        return Vec::new();
    };

    task_inventory
        .read(cx)
        .resolve_global_tasks_with_tag(GIT_COMMAND_TASK_TAG, &task_context)
}
