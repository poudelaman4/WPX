#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Span {
    pub file_id: u32,
    pub start: u32,
    pub end: u32,
}

impl Span {
    pub fn new(file_id: u32, start: u32, end: u32) -> Self {
        Span { file_id, start, end }
    }

    pub fn merge(a: Span, b: Span) -> Self {
        Span {
            file_id: a.file_id,
            start: a.start.min(b.start),
            end: a.end.max(b.end),
        }
    }

    pub fn to(start: Span, end: Span) -> Self {
        Span::merge(start, end)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Ident {
    pub name: String,
    pub span: Span,
}

impl Ident {
    pub fn new(name: impl Into<String>, span: Span) -> Self {
        Ident { name: name.into(), span }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Literal {
    Int(i64),
    Str(String),
    Bool(bool),
    Null,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Type {
    pub base: TypeBase,
    pub nullable_count: u32,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub enum TypeBase {
    Named { name: String, args: Vec<Type> },
    Decimal { precision: u32, scale: u32 },
}

#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    Lit { value: Literal, span: Span },
    Ident(Ident),
    Self_ { span: Span },
    Unary { op: UnaryOp, expr: Box<Expr>, span: Span },
    Binary { op: BinOp, lhs: Box<Expr>, rhs: Box<Expr>, span: Span },
    Coalesce { lhs: Box<Expr>, rhs: Box<Expr>, span: Span },
    Member { target: Box<Expr>, name: Ident, span: Span },
    Index { target: Box<Expr>, index: Box<Expr>, span: Span },
    Call { target: Box<Expr>, args: Vec<Expr>, span: Span },
    Try { expr: Box<Expr>, span: Span },
    List { items: Vec<Expr>, span: Span },
    Record { entries: Vec<RecordEntry>, span: Span },
    Empty { span: Span },
    Match { subject: Box<Expr>, arms: Vec<MatchArm>, span: Span },
    Template { items: Vec<TemplateItem>, span: Span },
    Block(Block),
}

impl Expr {
    pub fn span(&self) -> Span {
        match self {
            Expr::Lit { span, .. } => *span,
            Expr::Ident(i) => i.span,
            Expr::Self_ { span } => *span,
            Expr::Unary { span, .. } => *span,
            Expr::Binary { span, .. } => *span,
            Expr::Coalesce { span, .. } => *span,
            Expr::Member { span, .. } => *span,
            Expr::Index { span, .. } => *span,
            Expr::Call { span, .. } => *span,
            Expr::Try { span, .. } => *span,
            Expr::List { span, .. } => *span,
            Expr::Record { span, .. } => *span,
            Expr::Empty { span } => *span,
            Expr::Match { span, .. } => *span,
            Expr::Template { span, .. } => *span,
            Expr::Block(b) => b.span,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnaryOp {
    Not,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Lt,
    Le,
    Gt,
    Ge,
    Eq,
    Ne,
    And,
    Or,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RecordEntry {
    pub key: RecordKey,
    pub value: Expr,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub enum RecordKey {
    Ident(String),
    Keyword(String),
    Str(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct MatchArm {
    pub pattern: Pattern,
    pub value: Expr,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Pattern {
    Literal(Literal),
    Wildcard { span: Span },
    Success { payload: ConstructorPayload, span: Span },
    Failure { payload: ConstructorPayload, span: Span },
}

#[derive(Clone, Debug, PartialEq)]
pub enum ConstructorPayload {
    Bind(Ident),
    Discard { span: Span },
}

#[derive(Clone, Debug, PartialEq)]
pub enum TemplateItem {
    TableOf { query: Expr, alias: Option<Ident>, span: Span },
    Columns { items: Vec<TemplateItem>, span: Span },
    Element { name: Ident, args: ElementArgs, body: Option<Vec<TemplateItem>>, span: Span },
    Output(Expr),
    UnsafePhp { raw: String, span: Span },
    Return { value: Option<Expr>, span: Span },
}

#[derive(Clone, Debug, PartialEq)]
pub enum ElementArgs {
    None,
    Attrs(Vec<TemplateAttr>),
    Expr(Expr),
}

#[derive(Clone, Debug, PartialEq)]
pub struct TemplateAttr {
    pub name: String,
    pub value: Expr,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    pub statements: Vec<Statement>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Statement {
    Let { name: BindingName, ty: Option<Type>, value: Expr, span: Span },
    Const { name: Ident, ty: Option<Type>, value: Expr, span: Span },
    Assign { target: Expr, value: Expr, span: Span },
    Return { value: Option<Expr>, span: Span },
    If { condition: Expr, then_block: Block, else_ifs: Vec<(Expr, Block)>, else_block: Option<Block>, span: Span },
    For { name: Ident, iterable: Expr, body: Block, span: Span },
    While { condition: Expr, body: Block, span: Span },
    Break { span: Span },
    Continue { span: Span },
    UnsafePhp { raw: String, span: Span },
    Transaction { body: Block, span: Span },
    Expr { expr: Expr, span: Span },
}

#[derive(Clone, Debug, PartialEq)]
pub enum BindingName {
    Name(Ident),
    Discard { span: Span },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Param {
    pub name: Ident,
    pub ty: Type,
    pub default: Option<Literal>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub enum CompilationUnit {
    App(AppFile),
    Module(ModuleFile),
}

#[derive(Clone, Debug, PartialEq)]
pub struct AppFile {
    pub imports: Vec<ImportDecl>,
    pub plugin: PluginDecl,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ModuleFile {
    pub imports: Vec<ImportDecl>,
    pub decls: Vec<TopDecl>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ImportDecl {
    Bare { source: String, span: Span },
    Named { names: Vec<ImportName>, source: String, span: Span },
}

#[derive(Clone, Debug, PartialEq)]
pub struct ImportName {
    pub name: Ident,
    pub alias: Option<Ident>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PluginDecl {
    pub name: Ident,
    pub header: HeaderDecl,
    pub imports: Vec<ImportDecl>,
    pub decls: Vec<TopDecl>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HeaderDecl {
    pub entries: Vec<HeaderEntry>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub enum HeaderEntry {
    Name { value: String, span: Span },
    Slug { value: String, span: Span },
    Version { value: String, span: Span },
    Requires { requirements: Vec<Requirement>, span: Span },
    ApiVersion { value: String, span: Span },
    DropOnUninstall { value: bool, span: Span },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Requirement {
    pub target: String,
    pub constraint: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ModuleBinding {
    pub public: bool,
    pub is_const: bool,
    pub name: Ident,
    pub ty: Option<Type>,
    pub value: Expr,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub enum TopDecl {
    ModuleBinding(ModuleBinding),
    Fn(FnDecl),
    Class(ClassDecl),
    Model(ModelDecl),
    PostType(PostTypeDecl),
    Taxonomy(TaxonomyDecl),
    Endpoint(EndpointDecl),
    Hook(HookDecl),
    Filter(FilterDecl),
    AdminPage(AdminPageDecl),
    Block(BlockDecl),
    Component(ComponentDecl),
}

#[derive(Clone, Debug, PartialEq)]
pub struct FnDecl {
    pub public: bool,
    pub name: Ident,
    pub params: Vec<Param>,
    pub return_type: Option<Type>,
    pub body: Block,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ClassDecl {
    pub public: bool,
    pub name: Ident,
    pub members: Vec<ClassMember>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ClassMember {
    Field { is_const: bool, name: Ident, ty: Type, default: Option<Expr>, span: Span },
    Fn(FnDecl),
}

#[derive(Clone, Debug, PartialEq)]
pub struct ModelDecl {
    pub public: bool,
    pub name: Ident,
    pub members: Vec<ModelMember>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ModelMember {
    Storage { kind: StorageKind, span: Span },
    Table { name: String, span: Span },
    PostType { name: String, span: Span },
    Field(ModelField),
    Fn(FnDecl),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StorageKind {
    Table,
    PostMeta,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ModelField {
    pub name: Ident,
    pub ty: Type,
    pub options: FieldOptions,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct FieldOptions {
    pub primary: bool,
    pub default: Option<Literal>,
    pub auto: Option<AutoKind>,
    pub validate: Option<Constraint>,
    pub index: bool,
    pub unique: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AutoKind {
    Now,
    Uuid,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Constraint {
    pub atoms: Vec<ConstraintAtom>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ConstraintAtom {
    pub name: String,
    pub args: Vec<Expr>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PostTypeDecl {
    pub public: bool,
    pub name: String,
    pub entries: Vec<PostTypeEntry>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub enum PostTypeEntry {
    Label { value: String, span: Span },
    Public { value: bool, span: Span },
    ShowUi { value: bool, span: Span },
    Supports { value: Vec<Expr>, span: Span },
    ShowInRest { value: bool, span: Span },
    RestBase { value: String, span: Span },
}

#[derive(Clone, Debug, PartialEq)]
pub struct TaxonomyDecl {
    pub public: bool,
    pub slug: String,
    pub entries: Vec<TaxonomyEntry>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub enum TaxonomyEntry {
    For { post_types: Vec<String>, span: Span },
    Label { value: String, span: Span },
    Public { value: bool, span: Span },
    Hierarchical { value: bool, span: Span },
    ShowUi { value: bool, span: Span },
    ShowInRest { value: bool, span: Span },
    RestBase { value: String, span: Span },
}

#[derive(Clone, Debug, PartialEq)]
pub struct EndpointDecl {
    pub public: bool,
    pub method: HttpMethod,
    pub path: String,
    pub items: Vec<EndpointItem>,
    pub span: Span,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HttpMethod {
    Get,
    Head,
    Post,
    Put,
    Patch,
    Delete,
}

#[derive(Clone, Debug, PartialEq)]
pub enum EndpointItem {
    Permission { permission: Permission, span: Span },
    Csrf { kind: CsrfKind, span: Span },
    Action { name: String, span: Span },
    Paginate { default: i64, max: i64, span: Span },
    Params { params: Vec<Param>, span: Span },
    Sanitize { entries: Vec<SanitizeEntry>, span: Span },
    Validate { entries: Vec<ValidateEntry>, span: Span },
    Statement(Statement),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Permission {
    pub kind: PermissionKind,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub enum PermissionKind {
    Public,
    Capability(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CsrfKind {
    Core,
    Form,
    Ajax,
    Custom,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SanitizeEntry {
    pub name: Ident,
    pub pipeline: Vec<String>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ValidateEntry {
    pub name: Ident,
    pub constraint: Constraint,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HookDecl {
    pub public: bool,
    pub name: Ident,
    pub params: Vec<Param>,
    /// Optional `priority: INT` registration metadata (Phase 6 addendum D-171).
    pub priority: Option<i64>,
    pub body: Block,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FilterDecl {
    pub public: bool,
    pub name: Ident,
    pub params: Vec<Param>,
    pub return_type: Type,
    /// Optional `priority: INT` registration metadata (Phase 6 addendum D-171).
    pub priority: Option<i64>,
    pub body: Block,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AdminPageDecl {
    pub public: bool,
    pub slug: String,
    pub items: Vec<AdminItem>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub enum AdminItem {
    Title { value: String, span: Span },
    Permission { permission: Permission, span: Span },
    Menu { entries: Vec<MenuEntry>, span: Span },
    Content { items: Vec<TemplateItem>, span: Span },
}

#[derive(Clone, Debug, PartialEq)]
pub enum MenuEntry {
    Label { value: String, span: Span },
    Position { value: i64, span: Span },
    Icon { value: String, span: Span },
}

#[derive(Clone, Debug, PartialEq)]
pub struct ComponentDecl {
    pub public: bool,
    pub name: Ident,
    pub params: Vec<Param>,
    pub body: Block,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BlockDecl {
    pub public: bool,
    pub name: String,
    pub items: Vec<BlockItem>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub enum BlockItem {
    Title { value: String, span: Span },
    Category { value: String, span: Span },
    Permission { permission: Permission, span: Span },
    Attributes { entries: Vec<AttributeEntry>, span: Span },
    Render { attributes_param: Ident, body: Block, span: Span },
    Edit { attributes_param: Ident, set_attributes_param: Option<Ident>, body: Block, span: Span },
}

#[derive(Clone, Debug, PartialEq)]
pub struct AttributeEntry {
    pub name: String,
    pub ty: Type,
    pub default: Option<Literal>,
    pub span: Span,
}
