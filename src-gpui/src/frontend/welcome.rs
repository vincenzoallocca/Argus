//! What a start says once its window shows: settings that could not be read,
//! a graphics recovery, sensors to resume, an older privileged service and an
//! administrator start that fell back.
use super::*;
use widgets::ToastKind;

/// How long the notice that the saved settings could not be read stays
/// (ms), as long as the portable copy's: it asks for a restart.
const UNREAD_NOTICE_MS: u64 = 30_000;

impl Desktop {
    /// Started by the task manager replacement (Ctrl+Shift+Esc): the system
    /// may be struggling, so this run shows nothing that can wait. What it
    /// holds back (the notices below) comes at a later start.
    pub(in crate::frontend) fn holds_back(&self) -> bool {
        self.held.info.task_manager
    }

    pub(in crate::frontend) fn kernel_sensors_supported(&self) -> bool {
        self.held.info.kernel_sensors_supported
    }

    pub(in crate::frontend) fn check_welcome(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Settings that could not be read at start leave the defaults for
        // this run, which tell of no new version: only the notice, in a test
        // instance too.
        if self.held.settings.unread {
            self.notice_unread_settings();
            return;
        }
        if (self.overlay.welcome_checked || self.options.test) && self.overlay.recovery_checked
            || self.snapshot.is_none()
            || self.overlay.modal.is_some()
        {
            return;
        }
        if !self
            .host
            .get_window("main")
            .is_some_and(|w| w.is_visible().unwrap_or(false) && !w.is_minimized().unwrap_or(false))
        {
            return;
        }
        let welcome = !self.options.test && !self.overlay.welcome_checked;
        if welcome {
            self.overlay.welcome_checked = true;
        }
        if self.holds_back() {
            self.overlay.recovery_checked = true;
            return;
        }
        if welcome {
            self.check_service_version(window, cx);
        }
        if self.overlay.recovery_checked || self.overlay.modal.is_some() {
            return;
        }
        self.overlay.recovery_checked = true;
        if crate::graphics_startup::recovering() {
            self.toast_with(
                ToastKind::Error,
                label("settings.motion.acceleration.recovery"),
                20000,
                vec![(
                    label("shell.star.settings"),
                    Rc::new(
                        |this: &mut Desktop, window: &mut Window, cx: &mut Context<Desktop>| {
                            this.locate_setting("motion", "hardwareAcceleration", window, cx)
                        },
                    ),
                )],
            );
        }
        if self.held.settings.sensor_setup_pending
            && !self.held.settings.kernel_sensors
            && self.kernel_sensors_supported()
        {
            self.toast_with(
                ToastKind::Error,
                label("settings.sensors.resume"),
                20000,
                vec![
                    (
                        label("settings.privilege.broken.view"),
                        Rc::new(
                            |this: &mut Desktop, window: &mut Window, cx: &mut Context<Desktop>| {
                                this.locate_setting("privilege", "kernelSensors", window, cx)
                            },
                        ),
                    ),
                    (
                        label("shell.background.notice.quiet"),
                        Rc::new(
                            |this: &mut Desktop, window: &mut Window, cx: &mut Context<Desktop>| {
                                if !this.held.settings.kernel_sensors
                                    && this.held.settings.sensor_setup_pending
                                {
                                    this.set_sensors(false, window, cx);
                                }
                            },
                        ),
                    ),
                ],
            );
        }
    }

    /// The first start of a new version asks for the privileged service's
    /// status, to offer updating an older one (`offer_service_update`).
    fn check_service_version(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.held.settings.seen_version == env!("CARGO_PKG_VERSION") {
            return;
        }
        self.request(
            crate::app_command::AppCommand::NoteVersionSeen,
            Some(Answer::Settings),
            crate::app_command::RequestMeta::default(),
            window,
            cx,
        );
        self.overlay.offer_service = true;
        self.request(
            crate::app_command::AppCommand::PrivilegedServiceStatus,
            Some(Answer::Privilege),
            crate::app_command::RequestMeta::default(),
            window,
            cx,
        );
    }

    /// Says once, when the window is first in view, that the saved settings
    /// could not be read: this run uses the defaults and saves no change.
    fn notice_unread_settings(&mut self) {
        if self.overlay.unread_noticed
            || self.snapshot.is_none()
            || !self.host.get_window("main").is_some_and(|w| {
                w.is_visible().unwrap_or(false) && !w.is_minimized().unwrap_or(false)
            })
        {
            return;
        }
        self.overlay.unread_noticed = true;
        self.toast_titled(
            ToastKind::Error,
            Some(label("settings.unread.title")),
            label("settings.unread.notice"),
            UNREAD_NOTICE_MS,
            vec![],
        );
    }

    /// After an update of Argus, offers once to update an older privileged
    /// service, while the window is in view with no dialog open.
    pub(in crate::frontend) fn offer_service_update(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let visible = self
            .host
            .get_window("main")
            .is_some_and(|w| w.is_visible().unwrap_or(false) && !w.is_minimized().unwrap_or(false));
        if visible
            && self.overlay.modal.is_none()
            && self.overlay.offer_service
            && self.held.privilege.came()
        {
            self.overlay.offer_service = false;
            let app = env!("CARGO_PKG_VERSION");
            if let Some(service) = self.held.privilege.get()
                && service.state == argus_service::ServiceState::Running
                && service.authorized
                && service.version.as_deref() != Some(app)
            {
                let body = match &service.version {
                    Some(old) => tr!(
                        "settings.privilege.serviceUpdate.body",
                        serviceVersion = old,
                        version = app
                    ),
                    None => tr!("settings.privilege.serviceUpdate.bodyOlder", version = app),
                };
                self.ask(
                    label("settings.privilege.serviceUpdate.title"),
                    body,
                    label("settings.privilege.serviceUpdate.confirm"),
                    false,
                    |this, window, cx| {
                        this.service_action(argus_service::ManageServiceAction::Update, window, cx)
                    },
                    window,
                    cx,
                );
            }
        }
    }

    /// Once the window shows after a start whose administrator relaunch fell
    /// back to standard permissions, says so with the way to the setting; not
    /// over a question.
    pub(in crate::frontend) fn announce_administrator(&mut self) -> bool {
        if self.overlay.administrator_announced {
            return false;
        }
        // Only the status at start counts, as first told: a change may bring
        // another before this quarter-second clock first runs.
        let Some(start) = self.held.administrator_at_start.as_ref() else {
            return false;
        };
        let Some(error) = start
            .error
            .as_ref()
            .filter(|_| !start.elevated)
            .map(crate::errors::format_admin_error)
        else {
            self.overlay.administrator_announced = true;
            return false;
        };
        let visible = self
            .host
            .get_window("main")
            .is_some_and(|w| w.is_visible().unwrap_or(false));
        let blocked = self
            .overlay
            .modal
            .iter()
            .chain(&self.overlay.below)
            .any(|m| m.kind == dialogs::ModalKind::Confirm);
        if !visible || blocked {
            return false;
        }
        self.overlay.administrator_announced = true;
        self.toast_with(
            ToastKind::Error,
            error,
            15000,
            vec![(
                label("settings.administrator.title"),
                Rc::new(
                    |this: &mut Desktop, window: &mut Window, cx: &mut Context<Desktop>| {
                        this.locate_setting("privilege", "administrator", window, cx)
                    },
                ),
            )],
        );
        true
    }

    /// Places `parts` where the catalog text names them (`{name}`): a
    /// formatted text whose placeholders were filled with marker characters,
    /// each part set in the text's lines where its marker is, as the
    /// interface's inline keycaps.
    pub(in crate::frontend) fn rich(
        &self,
        text: String,
        parts: Vec<(char, AnyElement)>,
    ) -> AnyElement {
        inline::inline_text(
            text,
            parts
                .into_iter()
                .map(|(marker, element)| {
                    inline::part(marker, element, px(0.), inline::Align::Middle)
                })
                .collect(),
        )
        .into_any_element()
    }
}
