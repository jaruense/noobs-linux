
/// O form frmSettings: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmSettings {
    pub form: Form,
    pub pnlSettings: Panel,
    pub lblSetTitle: Label,
    pub lnSetHead: Rectangle,
    pub lblRecordDir: Label,
    pub lyRecordDir: Layout,
    pub btnRecordDir: Button,
    pub edtRecordDir: Edit,
    pub dlgRecordDir: OpenDialog,
    pub lblQuality: Label,
    pub cbQuality: ComboBox,
    pub lblQualityHint: Label,
    pub lblFps: Label,
    pub cbFps: ComboBox,
    pub lblTheme: Label,
    pub cbTheme: ComboBox,
    pub lyButtons: Layout,
    pub btnSave: Button,
    pub btnCancel: Button,
    pub lblVersion: Label,
    pub data: super::settings::Data,
}

/// Os componentes do frmSettings sem o estado, para o código fora dos handlers
/// (`FrmSettings::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmSettingsComponents {
    pub form: Form,
    pub pnlSettings: Panel,
    pub lblSetTitle: Label,
    pub lnSetHead: Rectangle,
    pub lblRecordDir: Label,
    pub lyRecordDir: Layout,
    pub btnRecordDir: Button,
    pub edtRecordDir: Edit,
    pub dlgRecordDir: OpenDialog,
    pub lblQuality: Label,
    pub cbQuality: ComboBox,
    pub lblQualityHint: Label,
    pub lblFps: Label,
    pub cbFps: ComboBox,
    pub lblTheme: Label,
    pub cbTheme: ComboBox,
    pub lyButtons: Layout,
    pub btnSave: Button,
    pub btnCancel: Button,
    pub lblVersion: Label,
}

impl std::ops::Deref for FrmSettings {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmSettings {
    /// Monta a instância de um frmSettings recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            pnlSettings: Panel { id: handles::resolve(ui, root, "pnlSettings", "Panel", &mut problems) },
            lblSetTitle: Label { id: handles::resolve(ui, root, "lblSetTitle", "Label", &mut problems) },
            lnSetHead: Rectangle { id: handles::resolve(ui, root, "lnSetHead", "Rectangle", &mut problems) },
            lblRecordDir: Label { id: handles::resolve(ui, root, "lblRecordDir", "Label", &mut problems) },
            lyRecordDir: Layout { id: handles::resolve(ui, root, "lyRecordDir", "Layout", &mut problems) },
            btnRecordDir: Button { id: handles::resolve(ui, root, "btnRecordDir", "Button", &mut problems) },
            edtRecordDir: Edit { id: handles::resolve(ui, root, "edtRecordDir", "Edit", &mut problems) },
            dlgRecordDir: OpenDialog { id: handles::resolve(ui, root, "dlgRecordDir", "OpenDialog", &mut problems) },
            lblQuality: Label { id: handles::resolve(ui, root, "lblQuality", "Label", &mut problems) },
            cbQuality: ComboBox { id: handles::resolve(ui, root, "cbQuality", "ComboBox", &mut problems) },
            lblQualityHint: Label { id: handles::resolve(ui, root, "lblQualityHint", "Label", &mut problems) },
            lblFps: Label { id: handles::resolve(ui, root, "lblFps", "Label", &mut problems) },
            cbFps: ComboBox { id: handles::resolve(ui, root, "cbFps", "ComboBox", &mut problems) },
            lblTheme: Label { id: handles::resolve(ui, root, "lblTheme", "Label", &mut problems) },
            cbTheme: ComboBox { id: handles::resolve(ui, root, "cbTheme", "ComboBox", &mut problems) },
            lyButtons: Layout { id: handles::resolve(ui, root, "lyButtons", "Layout", &mut problems) },
            btnSave: Button { id: handles::resolve(ui, root, "btnSave", "Button", &mut problems) },
            btnCancel: Button { id: handles::resolve(ui, root, "btnCancel", "Button", &mut problems) },
            lblVersion: Label { id: handles::resolve(ui, root, "lblVersion", "Label", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmSettings não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmSettingsComponents {
            form: instance.form,
            pnlSettings: instance.pnlSettings,
            lblSetTitle: instance.lblSetTitle,
            lnSetHead: instance.lnSetHead,
            lblRecordDir: instance.lblRecordDir,
            lyRecordDir: instance.lyRecordDir,
            btnRecordDir: instance.btnRecordDir,
            edtRecordDir: instance.edtRecordDir,
            dlgRecordDir: instance.dlgRecordDir,
            lblQuality: instance.lblQuality,
            cbQuality: instance.cbQuality,
            lblQualityHint: instance.lblQualityHint,
            lblFps: instance.lblFps,
            cbFps: instance.cbFps,
            lblTheme: instance.lblTheme,
            cbTheme: instance.cbTheme,
            lyButtons: instance.lyButtons,
            btnSave: instance.btnSave,
            btnCancel: instance.btnCancel,
            lblVersion: instance.lblVersion,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmSettings aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmSettings chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmSettingsComponents> {
        ui.form_components(ui.find_path("frmSettings")?)
    }

    /// Cria o frmSettings (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmSettings")
    }

    /// Cria mais um frmSettings dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmSettings`, `frmSettings2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmSettingsComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmSettings")?;
        let name = ui.free_name_in(parent, "frmSettings");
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

    /// Os componentes de uma instância do frmSettings (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmSettingsComponents> {
        ui.form_components(root)
    }

    /// O frmSettings aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmSettings, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmSettings> {
        ui.form_instance(ui.find_path("frmSettings")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmSettings> {
        let form = ui.find_path("frmSettings")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnRecordDir" => Some(self.btnRecordDir),
            "btnSave" => Some(self.btnSave),
            "btnCancel" => Some(self.btnCancel),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O ComboBox deste form com o nome (`None` se não há um ComboBox com ele).
    pub fn find_combo_box(&self, name: &str) -> Option<ComboBox> {
        match name {
            "cbQuality" => Some(self.cbQuality),
            "cbFps" => Some(self.cbFps),
            "cbTheme" => Some(self.cbTheme),
            _ => None,
        }
    }

    /// O ComboBox que disparou o evento (`None` se o `sender` não é um ComboBox deste form).
    pub fn sender_as_combo_box(&self, ui: &Ui, sender: ComponentId) -> Option<ComboBox> {
        self.find_combo_box(ui.name(sender)?)
    }

    /// O Edit deste form com o nome (`None` se não há um Edit com ele).
    pub fn find_edit(&self, name: &str) -> Option<Edit> {
        match name {
            "edtRecordDir" => Some(self.edtRecordDir),
            _ => None,
        }
    }

    /// O Edit que disparou o evento (`None` se o `sender` não é um Edit deste form).
    pub fn sender_as_edit(&self, ui: &Ui, sender: ComponentId) -> Option<Edit> {
        self.find_edit(ui.name(sender)?)
    }

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblSetTitle" => Some(self.lblSetTitle),
            "lblRecordDir" => Some(self.lblRecordDir),
            "lblQuality" => Some(self.lblQuality),
            "lblQualityHint" => Some(self.lblQualityHint),
            "lblFps" => Some(self.lblFps),
            "lblTheme" => Some(self.lblTheme),
            "lblVersion" => Some(self.lblVersion),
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
            "lyRecordDir" => Some(self.lyRecordDir),
            "lyButtons" => Some(self.lyButtons),
            _ => None,
        }
    }

    /// O Layout que disparou o evento (`None` se o `sender` não é um Layout deste form).
    pub fn sender_as_layout(&self, ui: &Ui, sender: ComponentId) -> Option<Layout> {
        self.find_layout(ui.name(sender)?)
    }

    /// O OpenDialog deste form com o nome (`None` se não há um OpenDialog com ele).
    pub fn find_open_dialog(&self, name: &str) -> Option<OpenDialog> {
        match name {
            "dlgRecordDir" => Some(self.dlgRecordDir),
            _ => None,
        }
    }

    /// O OpenDialog que disparou o evento (`None` se o `sender` não é um OpenDialog deste form).
    pub fn sender_as_open_dialog(&self, ui: &Ui, sender: ComponentId) -> Option<OpenDialog> {
        self.find_open_dialog(ui.name(sender)?)
    }

    /// O Panel deste form com o nome (`None` se não há um Panel com ele).
    pub fn find_panel(&self, name: &str) -> Option<Panel> {
        match name {
            "pnlSettings" => Some(self.pnlSettings),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }

    /// O Rectangle deste form com o nome (`None` se não há um Rectangle com ele).
    pub fn find_rectangle(&self, name: &str) -> Option<Rectangle> {
        match name {
            "lnSetHead" => Some(self.lnSetHead),
            _ => None,
        }
    }

    /// O Rectangle que disparou o evento (`None` se o `sender` não é um Rectangle deste form).
    pub fn sender_as_rectangle(&self, ui: &Ui, sender: ComponentId) -> Option<Rectangle> {
        self.find_rectangle(ui.name(sender)?)
    }
}
