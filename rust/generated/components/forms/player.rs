
/// O form frmPlayer: os componentes (resolvidos ao abrir; os que só existem em algumas
/// plataformas são `Option`) e o estado dele (`Data`, no arquivo do form). Cada janela
/// aberta tem a sua; os handlers são métodos dela.
pub struct FrmPlayer {
    pub form: Form,
    pub pnlPlayer: Panel,
    pub pnlPlayerHead: Panel,
    pub btnReveal: Button,
    pub lblPlayerTitle: Label,
    pub vidPlayer: VideoPlayer,
    pub data: super::player::Data,
}

/// Os componentes do frmPlayer sem o estado, para o código fora dos handlers
/// (`FrmPlayer::components(ui)`): uma cópia, que se usa à vontade com o `ui`.
#[derive(Clone, Copy, Debug)]
pub struct FrmPlayerComponents {
    pub form: Form,
    pub pnlPlayer: Panel,
    pub pnlPlayerHead: Panel,
    pub btnReveal: Button,
    pub lblPlayerTitle: Label,
    pub vidPlayer: VideoPlayer,
}

impl std::ops::Deref for FrmPlayer {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FrmPlayer {
    /// Monta a instância de um frmPlayer recém-criado (o `register` liga). Um componente que
    /// sumiu do form ou mudou de classe impede o form de abrir, com a lista do que não bate.
    pub fn bind(ui: &mut Ui, root: ComponentId) -> Result<Box<dyn std::any::Any>, String> {
        #[allow(unused_mut)] // um form sem componentes não acrescenta nada
        let mut problems: Vec<String> = Vec::new();
        let instance = Self {
            form: Form { id: root },
            pnlPlayer: Panel { id: handles::resolve(ui, root, "pnlPlayer", "Panel", &mut problems) },
            pnlPlayerHead: Panel { id: handles::resolve(ui, root, "pnlPlayerHead", "Panel", &mut problems) },
            btnReveal: Button { id: handles::resolve(ui, root, "btnReveal", "Button", &mut problems) },
            lblPlayerTitle: Label { id: handles::resolve(ui, root, "lblPlayerTitle", "Label", &mut problems) },
            vidPlayer: VideoPlayer { id: handles::resolve(ui, root, "vidPlayer", "VideoPlayer", &mut problems) },
            data: Default::default(),
        };
        if !problems.is_empty() {
            return Err(format!("o form frmPlayer não bate com o código: {}", problems.join("; ")));
        }
        ui.set_form_components(root, Box::new(FrmPlayerComponents {
            form: instance.form,
            pnlPlayer: instance.pnlPlayer,
            pnlPlayerHead: instance.pnlPlayerHead,
            btnReveal: instance.btnReveal,
            lblPlayerTitle: instance.lblPlayerTitle,
            vidPlayer: instance.vidPlayer,
        }));
        Ok(Box::new(instance))
    }

    /// Os componentes do frmPlayer aberto (o primeiro, se houver dois), sem o estado: valem
    /// também enquanto um handler dele roda, quando o `get` dá `None`. É o caminho no
    /// código que um handler do próprio frmPlayer chama (no handler mesmo, o `self`).
    pub fn components(ui: &Ui) -> Option<FrmPlayerComponents> {
        ui.form_components(ui.find_path("frmPlayer")?)
    }

    /// Cria o frmPlayer (ou devolve o que já está criado); mostrar é com
    /// `ui.show`.
    pub fn create(ui: &mut Ui) -> Result<ComponentId, aylis::prelude::Error> {
        ui.create_form("frmPlayer")
    }

    /// Cria mais um frmPlayer dentro de `parent` (uma linha, um cartão: cada um com a sua
    /// instância e os handlers falando com ela) e devolve os componentes dele. O nome
    /// segue livre no form de `parent` (`frmPlayer`, `frmPlayer2`...).
    pub fn create_in(ui: &mut Ui, parent: ComponentId) -> Result<FrmPlayerComponents, aylis::prelude::Error> {
        let root = ui.create_form_instance("frmPlayer")?;
        let name = ui.free_name_in(parent, "frmPlayer");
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

    /// Os componentes de uma instância do frmPlayer (a raiz dela: o `form.id` de um
    /// [`create_in`](Self::create_in)).
    pub fn components_of(ui: &Ui, root: ComponentId) -> Option<FrmPlayerComponents> {
        ui.form_components(root)
    }

    /// O frmPlayer aberto (o primeiro, se houver dois), para outro form ler ou mexer nele.
    ///
    /// Dentro de um handler do próprio frmPlayer, dá `None`: a instância está emprestada ao
    /// handler que roda. Ali, use o `self` do handler ou, no código chamado por ele,
    /// [`components`](Self::components) (em debug, o `None` por empréstimo avisa no stderr).
    pub fn get(ui: &Ui) -> Option<&FrmPlayer> {
        ui.form_instance(ui.find_path("frmPlayer")?)
    }

    pub fn get_mut(ui: &mut Ui) -> Option<&mut FrmPlayer> {
        let form = ui.find_path("frmPlayer")?;
        ui.form_instance_mut(form)
    }

    /// O Button deste form com o nome (`None` se não há um Button com ele).
    pub fn find_button(&self, name: &str) -> Option<Button> {
        match name {
            "btnReveal" => Some(self.btnReveal),
            _ => None,
        }
    }

    /// O Button que disparou o evento (`None` se o `sender` não é um Button deste form).
    pub fn sender_as_button(&self, ui: &Ui, sender: ComponentId) -> Option<Button> {
        self.find_button(ui.name(sender)?)
    }

    /// O Label deste form com o nome (`None` se não há um Label com ele).
    pub fn find_label(&self, name: &str) -> Option<Label> {
        match name {
            "lblPlayerTitle" => Some(self.lblPlayerTitle),
            _ => None,
        }
    }

    /// O Label que disparou o evento (`None` se o `sender` não é um Label deste form).
    pub fn sender_as_label(&self, ui: &Ui, sender: ComponentId) -> Option<Label> {
        self.find_label(ui.name(sender)?)
    }

    /// O Panel deste form com o nome (`None` se não há um Panel com ele).
    pub fn find_panel(&self, name: &str) -> Option<Panel> {
        match name {
            "pnlPlayer" => Some(self.pnlPlayer),
            "pnlPlayerHead" => Some(self.pnlPlayerHead),
            _ => None,
        }
    }

    /// O Panel que disparou o evento (`None` se o `sender` não é um Panel deste form).
    pub fn sender_as_panel(&self, ui: &Ui, sender: ComponentId) -> Option<Panel> {
        self.find_panel(ui.name(sender)?)
    }

    /// O VideoPlayer deste form com o nome (`None` se não há um VideoPlayer com ele).
    pub fn find_video_player(&self, name: &str) -> Option<VideoPlayer> {
        match name {
            "vidPlayer" => Some(self.vidPlayer),
            _ => None,
        }
    }

    /// O VideoPlayer que disparou o evento (`None` se o `sender` não é um VideoPlayer deste form).
    pub fn sender_as_video_player(&self, ui: &Ui, sender: ComponentId) -> Option<VideoPlayer> {
        self.find_video_player(ui.name(sender)?)
    }
}
