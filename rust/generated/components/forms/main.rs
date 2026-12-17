
/// O form frmMain: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmMain {
    pub form: Form,
    pub pnlSources: Panel,
    pub lnSourcesEdge: Rectangle,
    pub pnlRecordCard: Panel,
    pub lyCardHeader: Layout,
    pub dotStatus: Circle,
    pub btnSettings: Button,
    pub lblStatus: Label,
    pub lyTimer: FlowLayout,
    pub lblTimer: Label,
    pub lblTimerMs: Label,
    pub lblSize: Label,
    pub lyRecord: FlowLayout,
    pub btnRecord: RecordButton,
    pub lblRecordAction: Label,
    pub lnCard: Rectangle,
    pub pnlPause: Panel,
    pub btnPause: Button,
    pub lyReplayText: Layout,
    pub lblPause: Label,
    pub lblPauseStatus: Label,
    pub lnSources: Rectangle,
    pub pnlLegend: Panel,
    pub lnLegend: Rectangle,
    pub lyLegendTitle: Layout,
    pub lblLegendTitle: Label,
    pub lyLegend: Layout,
    pub scrSources: ScrollBox,
    pub lySources: Layout,
    pub lyMicsTitle: Layout,
    pub lblMicsCount: Label,
    pub lblMicsTitle: Label,
    pub lyMics: Layout,
    pub lySpeakersTitle: Layout,
    pub lblSpeakersCount: Label,
    pub lblSpeakersTitle: Label,
    pub lySpeakers: Layout,
    pub pnlRecordings: Panel,
    pub scrRecordings: ScrollBox,
    pub lyDisplays: Layout,
    pub lyDisplaysTitle: Layout,
    pub lblScreens: Label,
    pub lblScreensCount: Label,
    pub lblScreensMeta: Label,
    pub scrDisplays: ScreenLayout,
    pub lyLibrary: Layout,
    pub flowLibHead: FlowLayout,
    pub lyLibHeader: Layout,
    pub lblRecordings: Label,
    pub lblLibMeta: Label,
    pub lyLibTools: Layout,
    pub edLibSearch: Edit,
    pub btnLibOpenDir: Button,
    pub btnLibDelete: Button,
    pub lblLibEmpty: Label,
    pub lyLibContent: Layout,
    pub pmLibRecording: PopupMenu,
    pub miRecOpen: MenuItem,
    pub miRecReveal: MenuItem,
    pub miRecSep: MenuItem,
    pub miRecDelete: MenuItem,
    pub tstMain: ToastStack,
    pub data: super::main::Data,
}

/// Os componentes do frmMain sem o estado, para o código fora dos handlers
/// (`FrmMain::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmMainComponents {
    pub form: Form,
    pub pnlSources: Panel,
    pub lnSourcesEdge: Rectangle,
    pub pnlRecordCard: Panel,
    pub lyCardHeader: Layout,
    pub dotStatus: Circle,
    pub btnSettings: Button,
    pub lblStatus: Label,
    pub lyTimer: FlowLayout,
    pub lblTimer: Label,
    pub lblTimerMs: Label,
    pub lblSize: Label,
    pub lyRecord: FlowLayout,
    pub btnRecord: RecordButton,
    pub lblRecordAction: Label,
    pub lnCard: Rectangle,
    pub pnlPause: Panel,
    pub btnPause: Button,
    pub lyReplayText: Layout,
    pub lblPause: Label,
    pub lblPauseStatus: Label,
    pub lnSources: Rectangle,
    pub pnlLegend: Panel,
    pub lnLegend: Rectangle,
    pub lyLegendTitle: Layout,
    pub lblLegendTitle: Label,
    pub lyLegend: Layout,
    pub scrSources: ScrollBox,
    pub lySources: Layout,
    pub lyMicsTitle: Layout,
    pub lblMicsCount: Label,
    pub lblMicsTitle: Label,
    pub lyMics: Layout,
    pub lySpeakersTitle: Layout,
    pub lblSpeakersCount: Label,
    pub lblSpeakersTitle: Label,
    pub lySpeakers: Layout,
    pub pnlRecordings: Panel,
    pub scrRecordings: ScrollBox,
    pub lyDisplays: Layout,
    pub lyDisplaysTitle: Layout,
    pub lblScreens: Label,
    pub lblScreensCount: Label,
    pub lblScreensMeta: Label,
    pub scrDisplays: ScreenLayout,
    pub lyLibrary: Layout,
    pub flowLibHead: FlowLayout,
    pub lyLibHeader: Layout,
    pub lblRecordings: Label,
    pub lblLibMeta: Label,
    pub lyLibTools: Layout,
    pub edLibSearch: Edit,
    pub btnLibOpenDir: Button,
    pub btnLibDelete: Button,
    pub lblLibEmpty: Label,
    pub lyLibContent: Layout,
    pub pmLibRecording: PopupMenu,
    pub miRecOpen: MenuItem,
    pub miRecReveal: MenuItem,
    pub miRecSep: MenuItem,
    pub miRecDelete: MenuItem,
    pub tstMain: ToastStack,
}

impl std::ops::Deref for FrmMain {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmMain {
    /// Monta a instância de um frmMain recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            pnlSources: Panel { id: handles::resolve(ui, root, "pnlSources", "Panel", &mut problems) },
            lnSourcesEdge: Rectangle { id: handles::resolve(ui, root, "lnSourcesEdge", "Rectangle", &mut problems) },
            pnlRecordCard: Panel { id: handles::resolve(ui, root, "pnlRecordCard", "Panel", &mut problems) },
            lyCardHeader: Layout { id: handles::resolve(ui, root, "lyCardHeader", "Layout", &mut problems) },
            dotStatus: Circle { id: handles::resolve(ui, root, "dotStatus", "Circle", &mut problems) },
            btnSettings: Button { id: handles::resolve(ui, root, "btnSettings", "Button", &mut problems) },
            lblStatus: Label { id: handles::resolve(ui, root, "lblStatus", "Label", &mut problems) },
            lyTimer: FlowLayout { id: handles::resolve(ui, root, "lyTimer", "FlowLayout", &mut problems) },
            lblTimer: Label { id: handles::resolve(ui, root, "lblTimer", "Label", &mut problems) },
            lblTimerMs: Label { id: handles::resolve(ui, root, "lblTimerMs", "Label", &mut problems) },
            lblSize: Label { id: handles::resolve(ui, root, "lblSize", "Label", &mut problems) },
            lyRecord: FlowLayout { id: handles::resolve(ui, root, "lyRecord", "FlowLayout", &mut problems) },
            btnRecord: RecordButton { id: handles::resolve(ui, root, "btnRecord", "RecordButton", &mut problems) },
            lblRecordAction: Label { id: handles::resolve(ui, root, "lblRecordAction", "Label", &mut problems) },
            lnCard: Rectangle { id: handles::resolve(ui, root, "lnCard", "Rectangle", &mut problems) },
            pnlPause: Panel { id: handles::resolve(ui, root, "pnlPause", "Panel", &mut problems) },
            btnPause: Button { id: handles::resolve(ui, root, "btnPause", "Button", &mut problems) },
            lyReplayText: Layout { id: handles::resolve(ui, root, "lyReplayText", "Layout", &mut problems) },
            lblPause: Label { id: handles::resolve(ui, root, "lblPause", "Label", &mut problems) },
            lblPauseStatus: Label { id: handles::resolve(ui, root, "lblPauseStatus", "Label", &mut problems) },
            lnSources: Rectangle { id: handles::resolve(ui, root, "lnSources", "Rectangle", &mut problems) },
            pnlLegend: Panel { id: handles::resolve(ui, root, "pnlLegend", "Panel", &mut problems) },
            lnLegend: Rectangle { id: handles::resolve(ui, root, "lnLegend", "Rectangle", &mut problems) },
            lyLegendTitle: Layout { id: handles::resolve(ui, root, "lyLegendTitle", "Layout", &mut problems) },
            lblLegendTitle: Label { id: handles::resolve(ui, root, "lblLegendTitle", "Label", &mut problems) },
            lyLegend: Layout { id: handles::resolve(ui, root, "lyLegend", "Layout", &mut problems) },
            scrSources: ScrollBox { id: handles::resolve(ui, root, "scrSources", "ScrollBox", &mut problems) },
            lySources: Layout { id: handles::resolve(ui, root, "lySources", "Layout", &mut problems) },
            lyMicsTitle: Layout { id: handles::resolve(ui, root, "lyMicsTitle", "Layout", &mut problems) },
            lblMicsCount: Label { id: handles::resolve(ui, root, "lblMicsCount", "Label", &mut problems) },
            lblMicsTitle: Label { id: handles::resolve(ui, root, "lblMicsTitle", "Label", &mut problems) },
            lyMics: Layout { id: handles::resolve(ui, root, "lyMics", "Layout", &mut problems) },
            lySpeakersTitle: Layout { id: handles::resolve(ui, root, "lySpeakersTitle", "Layout", &mut problems) },
            lblSpeakersCount: Label { id: handles::resolve(ui, root, "lblSpeakersCount", "Label", &mut problems) },
            lblSpeakersTitle: Label { id: handles::resolve(ui, root, "lblSpeakersTitle", "Label", &mut problems) },
            lySpeakers: Layout { id: handles::resolve(ui, root, "lySpeakers", "Layout", &mut problems) },
            pnlRecordings: Panel { id: handles::resolve(ui, root, "pnlRecordings", "Panel", &mut problems) },
            scrRecordings: ScrollBox { id: handles::resolve(ui, root, "scrRecordings", "ScrollBox", &mut problems) },
            lyDisplays: Layout { id: handles::resolve(ui, root, "lyDisplays", "Layout", &mut problems) },
            lyDisplaysTitle: Layout { id: handles::resolve(ui, root, "lyDisplaysTitle", "Layout", &mut problems) },
            lblScreens: Label { id: handles::resolve(ui, root, "lblScreens", "Label", &mut problems) },
            lblScreensCount: Label { id: handles::resolve(ui, root, "lblScreensCount", "Label", &mut problems) },
            lblScreensMeta: Label { id: handles::resolve(ui, root, "lblScreensMeta", "Label", &mut problems) },
            scrDisplays: ScreenLayout { id: handles::resolve(ui, root, "scrDisplays", "ScreenLayout", &mut problems) },
            lyLibrary: Layout { id: handles::resolve(ui, root, "lyLibrary", "Layout", &mut problems) },
            flowLibHead: FlowLayout { id: handles::resolve(ui, root, "flowLibHead", "FlowLayout", &mut problems) },
            lyLibHeader: Layout { id: handles::resolve(ui, root, "lyLibHeader", "Layout", &mut problems) },
            lblRecordings: Label { id: handles::resolve(ui, root, "lblRecordings", "Label", &mut problems) },
            lblLibMeta: Label { id: handles::resolve(ui, root, "lblLibMeta", "Label", &mut problems) },
            lyLibTools: Layout { id: handles::resolve(ui, root, "lyLibTools", "Layout", &mut problems) },
            edLibSearch: Edit { id: handles::resolve(ui, root, "edLibSearch", "Edit", &mut problems) },
            btnLibOpenDir: Button { id: handles::resolve(ui, root, "btnLibOpenDir", "Button", &mut problems) },
            btnLibDelete: Button { id: handles::resolve(ui, root, "btnLibDelete", "Button", &mut problems) },
            lblLibEmpty: Label { id: handles::resolve(ui, root, "lblLibEmpty", "Label", &mut problems) },
            lyLibContent: Layout { id: handles::resolve(ui, root, "lyLibContent", "Layout", &mut problems) },
            pmLibRecording: PopupMenu { id: handles::resolve(ui, root, "pmLibRecording", "PopupMenu", &mut problems) },
            miRecOpen: MenuItem { id: handles::resolve(ui, root, "miRecOpen", "MenuItem", &mut problems) },
            miRecReveal: MenuItem { id: handles::resolve(ui, root, "miRecReveal", "MenuItem", &mut problems) },
            miRecSep: MenuItem { id: handles::resolve(ui, root, "miRecSep", "MenuItem", &mut problems) },
            miRecDelete: MenuItem { id: handles::resolve(ui, root, "miRecDelete", "MenuItem", &mut problems) },
            tstMain: ToastStack { id: handles::resolve(ui, root, "tstMain", "ToastStack", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmMain não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmMainComponents {
            form: instance.form,
            pnlSources: instance.pnlSources,
            lnSourcesEdge: instance.lnSourcesEdge,
            pnlRecordCard: instance.pnlRecordCard,
            lyCardHeader: instance.lyCardHeader,
            dotStatus: instance.dotStatus,
            btnSettings: instance.btnSettings,
            lblStatus: instance.lblStatus,
            lyTimer: instance.lyTimer,
            lblTimer: instance.lblTimer,
            lblTimerMs: instance.lblTimerMs,
            lblSize: instance.lblSize,
            lyRecord: instance.lyRecord,
            btnRecord: instance.btnRecord,
            lblRecordAction: instance.lblRecordAction,
            lnCard: instance.lnCard,
            pnlPause: instance.pnlPause,
            btnPause: instance.btnPause,
            lyReplayText: instance.lyReplayText,
            lblPause: instance.lblPause,
            lblPauseStatus: instance.lblPauseStatus,
            lnSources: instance.lnSources,
            pnlLegend: instance.pnlLegend,
            lnLegend: instance.lnLegend,
            lyLegendTitle: instance.lyLegendTitle,
            lblLegendTitle: instance.lblLegendTitle,
            lyLegend: instance.lyLegend,
            scrSources: instance.scrSources,
            lySources: instance.lySources,
            lyMicsTitle: instance.lyMicsTitle,
            lblMicsCount: instance.lblMicsCount,
            lblMicsTitle: instance.lblMicsTitle,
            lyMics: instance.lyMics,
            lySpeakersTitle: instance.lySpeakersTitle,
            lblSpeakersCount: instance.lblSpeakersCount,
            lblSpeakersTitle: instance.lblSpeakersTitle,
            lySpeakers: instance.lySpeakers,
            pnlRecordings: instance.pnlRecordings,
            scrRecordings: instance.scrRecordings,
            lyDisplays: instance.lyDisplays,
            lyDisplaysTitle: instance.lyDisplaysTitle,
            lblScreens: instance.lblScreens,
            lblScreensCount: instance.lblScreensCount,
            lblScreensMeta: instance.lblScreensMeta,
            scrDisplays: instance.scrDisplays,
            lyLibrary: instance.lyLibrary,
            flowLibHead: instance.flowLibHead,
            lyLibHeader: instance.lyLibHeader,
            lblRecordings: instance.lblRecordings,
            lblLibMeta: instance.lblLibMeta,
            lyLibTools: instance.lyLibTools,
            edLibSearch: instance.edLibSearch,
            btnLibOpenDir: instance.btnLibOpenDir,
            btnLibDelete: instance.btnLibDelete,
            lblLibEmpty: instance.lblLibEmpty,
            lyLibContent: instance.lyLibContent,
            pmLibRecording: instance.pmLibRecording,
            miRecOpen: instance.miRecOpen,
            miRecReveal: instance.miRecReveal,
            miRecSep: instance.miRecSep,
            miRecDelete: instance.miRecDelete,
            tstMain: instance.tstMain,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmMain aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmMain chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmMainComponents> {
        ui.form_components(ui.find_path("frmMain")?)
    }

    /// Cria o frmMain (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmMain")
    }

    /// Cria mais um frmMain dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmMain`, `frmMain2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmMainComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmMain")?;
        let name = ui.free_name_in(parent, "frmMain");
        if let Err(e) = ui.set_name(root, &name).and_then(|_| ui.set_parent(root, Some(parent))) {
            ui.free(root);
            return Err(e);
        }
        // Como o componente Frame: sem `fill` próprio, transparente (G05).
        if matches!(ui.get_prop(root, "fill"), Ok(aylis::prelude::PropValue::Null)) {
            let _ = ui.set_prop(root, "fill", aylis::prelude::Color::TRANSPARENT);
        }
        ui.form_components(root).ok_or(aylis::prelude::Error::InvalidId)
    }

    /// Os componentes de uma instância do frmMain (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmMainComponents> {
        ui.form_components(root)
    }

    /// O frmMain aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmMain, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmMain> {
        ui.form_instance(ui.find_path("frmMain")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmMain> {
        let form = ui.find_path("frmMain")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnSettings" => Some(self.btnSettings),
            "btnPause" => Some(self.btnPause),
            "btnLibOpenDir" => Some(self.btnLibOpenDir),
            "btnLibDelete" => Some(self.btnLibDelete),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O Circle deste form com o nome (`None` se não há um Circle com ele).
    pub fn find_circle(&self, name: &str) -> Option<Circle> {
        match name {
            "dotStatus" => Some(self.dotStatus),
            _ => None,
        }
    }

    /// O Circle que disparou o evento (`None` se o `sender` não é um Circle deste form).
    pub fn sender_as_circle(&self, ui: &Ui, sender: ComponentId) -> Option<Circle> {
        self.find_circle(ui.name(sender)?)
    }

    /// O Edit deste form com o nome (`None` se não há um Edit com ele).
    pub fn find_edit(&self, name: &str) -> Option<Edit> {
        match name {
            "edLibSearch" => Some(self.edLibSearch),
            _ => None,
        }
    }

    /// O Edit que disparou o evento (`None` se o `sender` não é um Edit deste form).
    pub fn sender_as_edit(&self, ui: &Ui, sender: ComponentId) -> Option<Edit> {
        self.find_edit(ui.name(sender)?)
    }

    /// O FlowLayout deste form com o nome (`None` se não há um FlowLayout com ele).
    pub fn find_flow_layout(&self, name: &str) -> Option<FlowLayout> {
        match name {
            "lyTimer" => Some(self.lyTimer),
            "lyRecord" => Some(self.lyRecord),
            "flowLibHead" => Some(self.flowLibHead),
            _ => None,
        }
    }

    /// O FlowLayout que disparou o evento (`None` se o `sender` não é um FlowLayout deste form).
    pub fn sender_as_flow_layout(&self, ui: &Ui, sender: ComponentId) -> Option<FlowLayout> {
        self.find_flow_layout(ui.name(sender)?)
    }

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblStatus" => Some(self.lblStatus),
            "lblTimer" => Some(self.lblTimer),
            "lblTimerMs" => Some(self.lblTimerMs),
            "lblSize" => Some(self.lblSize),
            "lblRecordAction" => Some(self.lblRecordAction),
            "lblPause" => Some(self.lblPause),
            "lblPauseStatus" => Some(self.lblPauseStatus),
            "lblLegendTitle" => Some(self.lblLegendTitle),
            "lblMicsCount" => Some(self.lblMicsCount),
            "lblMicsTitle" => Some(self.lblMicsTitle),
            "lblSpeakersCount" => Some(self.lblSpeakersCount),
            "lblSpeakersTitle" => Some(self.lblSpeakersTitle),
            "lblScreens" => Some(self.lblScreens),
            "lblScreensCount" => Some(self.lblScreensCount),
            "lblScreensMeta" => Some(self.lblScreensMeta),
            "lblRecordings" => Some(self.lblRecordings),
            "lblLibMeta" => Some(self.lblLibMeta),
            "lblLibEmpty" => Some(self.lblLibEmpty),
            _ => None,
        }
    }

    /// O Label que disparou o evento (`None` se o `sender` não é um Label deste form).
    pub fn sender_as_label(&self, ui: &Ui, sender: ComponentId) -> Option<Label> {
        self.find_label(ui.name(sender)?)
    }

    /// O Layout deste form com o nome (`None` se não há um Layout com ele).
    pub fn find_layout(&self, name: &str) -> Option<Layout> {
        match name {
            "lyCardHeader" => Some(self.lyCardHeader),
            "lyReplayText" => Some(self.lyReplayText),
            "lyLegendTitle" => Some(self.lyLegendTitle),
            "lyLegend" => Some(self.lyLegend),
            "lySources" => Some(self.lySources),
            "lyMicsTitle" => Some(self.lyMicsTitle),
            "lyMics" => Some(self.lyMics),
            "lySpeakersTitle" => Some(self.lySpeakersTitle),
            "lySpeakers" => Some(self.lySpeakers),
            "lyDisplays" => Some(self.lyDisplays),
            "lyDisplaysTitle" => Some(self.lyDisplaysTitle),
            "lyLibrary" => Some(self.lyLibrary),
            "lyLibHeader" => Some(self.lyLibHeader),
            "lyLibTools" => Some(self.lyLibTools),
            "lyLibContent" => Some(self.lyLibContent),
            _ => None,
        }
    }

    /// O Layout que disparou o evento (`None` se o `sender` não é um Layout deste form).
    pub fn sender_as_layout(&self, ui: &Ui, sender: ComponentId) -> Option<Layout> {
        self.find_layout(ui.name(sender)?)
    }

    /// O MenuItem deste form com o nome (`None` se não há um MenuItem com ele).
    pub fn find_menu_item(&self, name: &str) -> Option<MenuItem> {
        match name {
            "miRecOpen" => Some(self.miRecOpen),
            "miRecReveal" => Some(self.miRecReveal),
            "miRecSep" => Some(self.miRecSep),
            "miRecDelete" => Some(self.miRecDelete),
            _ => None,
        }
    }

    /// O MenuItem que disparou o evento (`None` se o `sender` não é um MenuItem deste form).
    pub fn sender_as_menu_item(&self, ui: &Ui, sender: ComponentId) -> Option<MenuItem> {
        self.find_menu_item(ui.name(sender)?)
    }

    /// O Panel deste form com o nome (`None` se não há um Panel com ele).
    pub fn find_panel(&self, name: &str) -> Option<Panel> {
        match name {
            "pnlSources" => Some(self.pnlSources),
            "pnlRecordCard" => Some(self.pnlRecordCard),
            "pnlPause" => Some(self.pnlPause),
            "pnlLegend" => Some(self.pnlLegend),
            "pnlRecordings" => Some(self.pnlRecordings),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }

    /// O PopupMenu deste form com o nome (`None` se não há um PopupMenu com ele).
    pub fn find_popup_menu(&self, name: &str) -> Option<PopupMenu> {
        match name {
            "pmLibRecording" => Some(self.pmLibRecording),
            _ => None,
        }
    }

    /// O PopupMenu que disparou o evento (`None` se o `sender` não é um PopupMenu deste form).
    pub fn sender_as_popup_menu(&self, ui: &Ui, sender: ComponentId) -> Option<PopupMenu> {
        self.find_popup_menu(ui.name(sender)?)
    }

    /// O RecordButton deste form com o nome (`None` se não há um RecordButton com ele).
    pub fn find_record_button(&self, name: &str) -> Option<RecordButton> {
        match name {
            "btnRecord" => Some(self.btnRecord),
            _ => None,
        }
    }

    /// O RecordButton que disparou o evento (`None` se o `sender` não é um RecordButton deste form).
    pub fn sender_as_record_button(&self, ui: &Ui, sender: ComponentId) -> Option<RecordButton> {
        self.find_record_button(ui.name(sender)?)
    }

    /// O Rectangle deste form com o nome (`None` se não há um Rectangle com ele).
    pub fn find_rectangle(&self, name: &str) -> Option<Rectangle> {
        match name {
            "lnSourcesEdge" => Some(self.lnSourcesEdge),
            "lnCard" => Some(self.lnCard),
            "lnSources" => Some(self.lnSources),
            "lnLegend" => Some(self.lnLegend),
            _ => None,
        }
    }

    /// O Rectangle que disparou o evento (`None` se o `sender` não é um Rectangle deste form).
    pub fn sender_as_rectangle(&self, ui: &Ui, sender: ComponentId) -> Option<Rectangle> {
        self.find_rectangle(ui.name(sender)?)
    }

    /// O ScreenLayout deste form com o nome (`None` se não há um ScreenLayout com ele).
    pub fn find_screen_layout(&self, name: &str) -> Option<ScreenLayout> {
        match name {
            "scrDisplays" => Some(self.scrDisplays),
            _ => None,
        }
    }

    /// O ScreenLayout que disparou o evento (`None` se o `sender` não é um ScreenLayout deste form).
    pub fn sender_as_screen_layout(&self, ui: &Ui, sender: ComponentId) -> Option<ScreenLayout> {
        self.find_screen_layout(ui.name(sender)?)
    }

    /// O ScrollBox deste form com o nome (`None` se não há um ScrollBox com ele).
    pub fn find_scroll_box(&self, name: &str) -> Option<ScrollBox> {
        match name {
            "scrSources" => Some(self.scrSources),
            "scrRecordings" => Some(self.scrRecordings),
            _ => None,
        }
    }

    /// O ScrollBox que disparou o evento (`None` se o `sender` não é um ScrollBox deste form).
    pub fn sender_as_scroll_box(&self, ui: &Ui, sender: ComponentId) -> Option<ScrollBox> {
        self.find_scroll_box(ui.name(sender)?)
    }

    /// O ToastStack deste form com o nome (`None` se não há um ToastStack com ele).
    pub fn find_toast_stack(&self, name: &str) -> Option<ToastStack> {
        match name {
            "tstMain" => Some(self.tstMain),
            _ => None,
        }
    }

    /// O ToastStack que disparou o evento (`None` se o `sender` não é um ToastStack deste form).
    pub fn sender_as_toast_stack(&self, ui: &Ui, sender: ComponentId) -> Option<ToastStack> {
        self.find_toast_stack(ui.name(sender)?)
    }
}
