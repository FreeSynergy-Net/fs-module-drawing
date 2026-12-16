//! The drawing module as a `ModuleCore` for `fs_rpc::Guarded`: the forms `rows` and `single-record`, and the commands `drawing.list`,
//! `drawing.get`, `drawing.create` and `drawing.edit`, and nothing else.
//!
//! Pattern: Adapter - binds `FormSource` (`page`, `invoke`) to the port `Drawings` (generic, so every store runs the very same core).
//! The order check -> change -> report stands once in `Guarded<DrawingCore>`. Deviation: nothing can be taken back yet (delete and
//! restore come with the trash), so `changes` is empty and `command_of` names nothing; the door answers `unknown-change` to every revert.
//! Rights are asked by `Guarded` and, once more before any read of the store, by `page`.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract `ModuleCore`
#![allow(clippy::unused_async_trait_impl)] // the trait is async, some methods have nothing to await

use fs_drawing_module::{DrawingId, DrawingLimits, Drawings, PageRequest, ShapeKinds};
use fs_format_svg::SvgFormat;
use fs_kernel_interfaces::module::kinds;
use fs_kernel_interfaces::module::{
    Applied, Blob, ChangeFeed, ChangePage, ChangesQuery, ClearedRevert, Context, Declaration,
    ModuleCore, ModuleRead, Page, PageQuery, Refusal, RightsRules, StepRef,
};
use fs_kernel_interfaces::object::Stamped;
use fs_kernel_types::Utc;

use crate::catalog::declared;
use crate::errors::refusal_of;
use crate::forms::{
    COMMAND_CREATE, COMMAND_EDIT, COMMAND_EXPORT, COMMAND_GET, COMMAND_IMPORT, COMMAND_LIST,
    COMMAND_SHAPE_ADD, COMMAND_SHAPE_FRAME, COMMAND_SHAPE_PLACE, COMMAND_SHAPE_REMOVE, LEVEL,
    PROVIDER, Served, refuse, served,
};
use crate::limits::Limits;
use crate::rows::{frame_kind, row, whole};

/// The drawing module over one store of drawings, the limits it keeps and the rules that say who may.
pub struct DrawingCore<R> {
    pub(crate) drawings: R,
    pub(crate) limits: Limits,
    pub(crate) kinds: ShapeKinds,
    rules: Box<dyn RightsRules>,
    pub(crate) svg: SvgFormat,
    declared: Declaration,
}

impl<R: Drawings + 'static> DrawingCore<R> {
    /// The module over `drawings` with these `limits`; `rules` say who may.
    #[must_use]
    pub fn new(drawings: R, limits: Limits, rules: Box<dyn RightsRules>) -> Self {
        Self {
            drawings,
            limits,
            kinds: ShapeKinds::standard(DrawingLimits::standard()),
            rules,
            svg: SvgFormat::standard(),
            declared: declared(),
        }
    }

    async fn rows_page(&self, q: &PageQuery) -> Result<Page, Refusal> {
        if !q.scope.is_empty() && q.scope != "all" {
            return Err(refuse(
                kinds::UNKNOWN_SCOPE,
                "the rows of this module have the scope \"all\" (or none)",
            ));
        }
        let skip = match q.cursor.trim() {
            "" => 0,
            c => c.parse::<usize>().map_err(|_| {
                refuse(
                    kinds::BAD_ARGUMENTS,
                    "cursor: is the cursor of a page before",
                )
            })?,
        };
        let listed = self
            .drawings
            .list(PageRequest {
                skip,
                take: self.limits.page.of(q.limit),
            })
            .await
            .map_err(|e| refusal_of(&e))?;
        let next = skip + listed.items.len();
        let mut page = Page::default();
        page.records = listed.items.iter().map(row).collect();
        page.total = Some(listed.total as u64);
        page.may = vec![COMMAND_CREATE.to_owned()];
        if next < listed.total {
            page.next = next.to_string();
        }
        Ok(page)
    }

    /// The kinds a frame tool can draw, from the registry of shape kinds (no second list).
    fn frame_kinds_page(&self) -> Page {
        let drawable = self.kinds.drawable();
        let mut page = Page::default();
        page.records = drawable.iter().map(frame_kind).collect();
        page.total = Some(drawable.len() as u64);
        page
    }

    /// One drawing, by its id as the scope.
    async fn record_page(&self, scope: &str) -> Result<Page, Refusal> {
        let id = DrawingId::read(scope.strip_prefix("urn:uuid:").unwrap_or(scope));
        let found = self.drawings.get(&id).await.map_err(|e| refusal_of(&e))?;
        let mut page = Page::default();
        page.records = vec![whole(&found)];
        page.total = Some(1);
        Ok(page)
    }
}

impl<R: Drawings + 'static> ModuleRead for DrawingCore<R> {
    fn level(&self) -> u32 {
        LEVEL
    }

    fn provider(&self) -> &str {
        PROVIDER
    }

    fn rules(&self) -> &dyn RightsRules {
        self.rules.as_ref()
    }

    fn declared(&self) -> &Declaration {
        &self.declared
    }

    async fn page(&self, cx: &Context, q: PageQuery) -> Result<Page, Refusal> {
        let Some(form) = served(&q.form) else {
            return Err(refuse(
                kinds::UNKNOWN_FORM,
                "this module draws rows@1.0.0, single-record@1.2.0 and frame-kinds@1.0.0",
            ));
        };
        if self.rules.hidden(cx, "", "").is_some() {
            return Ok(Page::default());
        }
        match form {
            Served::Rows => self.rows_page(&q).await,
            Served::Record => self.record_page(&q.scope).await,
            Served::FrameKinds => Ok(self.frame_kinds_page()),
        }
    }

    async fn blob(&self, _cx: &Context, _record: &str, _field: &str) -> Result<Blob, Refusal> {
        Err(refuse(
            kinds::UNSUPPORTED,
            "this module has no image or file field yet",
        ))
    }

    async fn changes(&self, _cx: &Context, _q: ChangesQuery) -> Result<ChangePage, Refusal> {
        Ok(ChangePage::default())
    }

    fn feed(&self, _sink: ChangeFeed) {
        // No change feed yet: the answer of a command tells the new record.
    }
}

impl<R: Drawings + 'static> ModuleCore for DrawingCore<R> {
    async fn apply(&self, sent: &Stamped) -> Result<Applied, Refusal> {
        let c = &sent.command().what;
        match c.command.as_str() {
            COMMAND_LIST => self.list(c).await,
            COMMAND_GET => self.get(c).await,
            COMMAND_CREATE => self.create(c).await,
            COMMAND_EDIT => self.edit(c).await,
            COMMAND_SHAPE_ADD => self.shape_add(c).await,
            COMMAND_SHAPE_FRAME => self.shape_frame(c).await,
            COMMAND_SHAPE_PLACE => self.shape_place(c).await,
            COMMAND_SHAPE_REMOVE => self.shape_remove(c).await,
            COMMAND_IMPORT => self.import(c).await,
            COMMAND_EXPORT => self.export(c).await,
            other => Err(refuse(
                kinds::UNKNOWN_COMMAND,
                format!("no command {other:?}"),
            )),
        }
    }

    /// Nothing can be taken back yet (delete and restore come with the trash over the activity log).
    async fn revert(
        &self,
        _cleared: ClearedRevert<'_>,
        _step: StepRef,
        _at: Utc,
    ) -> Result<Applied, Refusal> {
        Err(refuse(
            kinds::NOT_REVERTIBLE,
            "taking back comes with the trash over the activity log",
        ))
    }

    /// No change is recorded with its command: `None` for every change and every caller.
    async fn command_of(&self, _cx: &Context, _change: &str) -> Result<Option<String>, Refusal> {
        Ok(None)
    }
}
