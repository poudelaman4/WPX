<?php
declare(strict_types=1);

namespace Demo;

// wpx: main.wpx decl 0
final class Student
{
    public int $id;
    public string $name;
    public string $email;
    public string $balance;
    public ?string $nickname;
    public string $created_at;
    public function __construct(int $id = 0, string $name = '', string $email = '', string $balance = '0', ?string $nickname = null, string $created_at = '')
    {
        $this->id = $id;
        $this->name = $name;
        $this->email = $email;
        $this->balance = $balance;
        $this->nickname = $nickname;
        $this->created_at = $created_at;
    }
    public function toArray(): array
    {
        return ['id' => $this->id, 'name' => $this->name, 'email' => $this->email, 'balance' => $this->balance, 'nickname' => $this->nickname, 'created_at' => $this->created_at];
    }
    public static function fromRow(array $row): static
    {
        $o = (new \ReflectionClass(static::class))->newInstanceWithoutConstructor();
        $o->id = (int)(($row['id'] ?? null));
        $o->name = (string)(($row['name'] ?? null));
        $o->email = (string)(($row['email'] ?? null));
        $o->balance = (string)(($row['balance'] ?? null));
        $o->nickname = (($row['nickname'] ?? null) === null ? null : (string)(($row['nickname'] ?? null)));
        $o->created_at = (string)(($row['created_at'] ?? null));
        return $o;
    }
    public static function find(int $id): ?static
    {
        global $wpdb;
        $row = $wpdb->get_row($wpdb->prepare("SELECT `id`, `name`, `email`, `balance`, `nickname`, `created_at` FROM {$wpdb->prefix}students WHERE `id` = %d", $id), ARRAY_A);
        return $row === null ? null : static::fromRow($row);
    }
    public static function findOrFail(int $id): \Demo\WPX\Result
    {
        $row = static::find($id);
        return $row === null ? \Demo\WPX\Result::failure('not_found', 'Student not found.') : \Demo\WPX\Result::success($row);
    }
    public static function lock(int $id): \Demo\WPX\Result
    {
        global $wpdb;
        $row = $wpdb->get_row($wpdb->prepare("SELECT `id`, `name`, `email`, `balance`, `nickname`, `created_at` FROM {$wpdb->prefix}students WHERE `id` = %d FOR UPDATE", $id), ARRAY_A);
        return $row === null ? \Demo\WPX\Result::failure('not_found', 'Student not found.') : \Demo\WPX\Result::success(static::fromRow($row));
    }
    public static function refreshById(int $id): \Demo\WPX\Result
    {
        global $wpdb;
        $row = $wpdb->get_row($wpdb->prepare("SELECT `id`, `name`, `email`, `balance`, `nickname`, `created_at` FROM {$wpdb->prefix}students WHERE `id` = %d", $id), ARRAY_A);
        return $row === null ? \Demo\WPX\Result::failure('not_found', 'Student not found.') : \Demo\WPX\Result::success();
    }
    public function refresh(): \Demo\WPX\Result
    {
        global $wpdb;
        $row = $wpdb->get_row($wpdb->prepare("SELECT `id`, `name`, `email`, `balance`, `nickname`, `created_at` FROM {$wpdb->prefix}students WHERE `id` = %d", $this->id), ARRAY_A);
        if ($row === null) { return \Demo\WPX\Result::failure('not_found', 'Student not found.'); }
        $fresh = static::fromRow($row);
        $this->id = $fresh->id;
        $this->name = $fresh->name;
        $this->email = $fresh->email;
        $this->balance = $fresh->balance;
        $this->nickname = $fresh->nickname;
        $this->created_at = $fresh->created_at;
        return \Demo\WPX\Result::success();
    }
    public function save(): \Demo\WPX\Result
    {
        global $wpdb;
        $__wpx_sets = []; $__wpx_params = [];
        $__wpx_sets[] = '`name` = %s'; $__wpx_params[] = $this->name;
        $__wpx_sets[] = '`email` = %s'; $__wpx_params[] = $this->email;
        $__wpx_sets[] = '`balance` = %s'; $__wpx_params[] = $this->balance;
        if ($this->nickname !== null) { $__wpx_sets[] = '`nickname` = %s'; $__wpx_params[] = $this->nickname; } else { $__wpx_sets[] = '`nickname` = NULL'; }
        $__wpx_sets[] = '`created_at` = %s'; $__wpx_params[] = $this->created_at;
        $__wpx_params[] = $this->id;
        $__wpx_ok = $wpdb->query($wpdb->prepare("UPDATE {$wpdb->prefix}students SET " . \implode(', ', $__wpx_sets) . " WHERE `id` = %d", ...$__wpx_params));
        return $__wpx_ok === false ? \Demo\WPX\Result::failure('db_error', 'Database write failed.') : \Demo\WPX\Result::success();
    }
    public static function create(array $__wpx_r): \Demo\WPX\Result
    {
        global $wpdb;
        $__wpx_v = [];
        if (\array_key_exists('name', $__wpx_r)) { $__wpx_v['name'] = $__wpx_r['name']; }
        if (\array_key_exists('email', $__wpx_r)) { $__wpx_v['email'] = $__wpx_r['email']; }
        if (\array_key_exists('balance', $__wpx_r)) { $__wpx_v['balance'] = $__wpx_r['balance']; }
        elseif (true) { $__wpx_v['balance'] = '0'; }
        if (\array_key_exists('nickname', $__wpx_r)) { $__wpx_v['nickname'] = $__wpx_r['nickname']; }
        elseif (true) { $__wpx_v['nickname'] = null; }
        if (\array_key_exists('created_at', $__wpx_r)) { $__wpx_v['created_at'] = $__wpx_r['created_at']; }
        elseif (true) { $__wpx_v['created_at'] = \gmdate('Y-m-d H:i:s'); }
        $__wpx_cols = []; $__wpx_ph = []; $__wpx_params = [];
        $__wpx_cols[] = '`name`'; $__wpx_ph[] = '%s'; $__wpx_params[] = $__wpx_v['name'];
        $__wpx_cols[] = '`email`'; $__wpx_ph[] = '%s'; $__wpx_params[] = $__wpx_v['email'];
        $__wpx_cols[] = '`balance`'; $__wpx_ph[] = '%s'; $__wpx_params[] = $__wpx_v['balance'];
        if ($__wpx_v['nickname'] !== null) { $__wpx_cols[] = '`nickname`'; $__wpx_ph[] = '%s'; $__wpx_params[] = $__wpx_v['nickname']; }
        $__wpx_cols[] = '`created_at`'; $__wpx_ph[] = '%s'; $__wpx_params[] = $__wpx_v['created_at'];
        $__wpx_sql = \implode(', ', $__wpx_cols) === '' ? "INSERT INTO {$wpdb->prefix}students () VALUES ()" : "INSERT INTO {$wpdb->prefix}students (" . \implode(', ', $__wpx_cols) . ") VALUES (" . \implode(', ', $__wpx_ph) . ")";
        $__wpx_ok = $wpdb->query($wpdb->prepare($__wpx_sql, ...$__wpx_params));
        if ($__wpx_ok === false) { return \Demo\WPX\Result::failure('db_error', 'Database write failed.'); }
        $__wpx_v['id'] = (int) $wpdb->insert_id;
        return \Demo\WPX\Result::success(static::fromRow($__wpx_v));
    }
    private static function buildWhere(\Demo\WPX\Query $q): array
    {
        $conds = []; $params = [];
        foreach ($q->conditions as $c) { $conds[] = $c['sql']; foreach ($c['params'] as $p) { $params[] = $p; } }
        return [$conds ? ' WHERE ' . \implode(' AND ', $conds) : '', $params];
    }
    public static function fetch(\Demo\WPX\Query $q): array
    {
        global $wpdb;
        [$where, $params] = static::buildWhere($q);
        $cols = $q->select !== null ? \implode(', ', \array_map(static fn($c) => '`' . $c . '`', $q->select)) : '`id`, `name`, `email`, `balance`, `nickname`, `created_at`';
        $sql = "SELECT $cols FROM {$wpdb->prefix}students";
        $sql .= $where;
        $orderParts = [];
        foreach ($q->orders as $o) { $orderParts[] = '`' . $o['field'] . '` ' . $o['dir']; }
        $orderParts[] = '`id` ASC';
        $sql .= ' ORDER BY ' . \implode(', ', $orderParts);
        if ($q->limit !== null) { $sql .= ' LIMIT %d'; $params[] = $q->limit; if ($q->offset > 0) { $sql .= ' OFFSET %d'; $params[] = $q->offset; } }
        $rows = $wpdb->get_results($wpdb->prepare($sql, ...$params), ARRAY_A) ?: [];
        $__wpx_casts = ['id' => static fn($v) => (int)($v), 'name' => static fn($v) => (string)($v), 'email' => static fn($v) => (string)($v), 'balance' => static fn($v) => (string)($v), 'nickname' => static fn($v) => ($v === null ? null : (string)($v)), 'created_at' => static fn($v) => (string)($v)];
        if ($q->select !== null) { foreach ($rows as &$__wpx_r) { foreach ($__wpx_r as $__wpx_k => $__wpx_v) { if (isset($__wpx_casts[$__wpx_k])) { $__wpx_r[$__wpx_k] = $__wpx_casts[$__wpx_k]($__wpx_v); } } } unset($__wpx_r); return $rows; }
        return \array_map(static fn($r) => static::fromRow($r), $rows);
    }
    public static function count(\Demo\WPX\Query $q): int
    {
        global $wpdb;
        [$where, $params] = static::buildWhere($q);
        $sql = "SELECT COUNT(*) FROM {$wpdb->prefix}students" . $where;
        return (int) $wpdb->get_var($wpdb->prepare($sql, ...$params));
    }
}

// wpx: main.wpx decl 1
function __wpx_ep_perm_1(): bool
{
    return \current_user_can('edit_posts');
}
function __wpx_ep_get_1(\WP_REST_Request $__wpx_request): mixed
{
    $__wpx_url = $__wpx_request->get_url_params();
    $id = (string) ($__wpx_url['id'] ?? '');
    $__wpx_c0 = $id;
    $sid = (\filter_var($__wpx_c0, \FILTER_VALIDATE_INT) === false ? null : (int) $__wpx_c0);
    if (($sid === null)) {
        $__wpx_br1 = \Demo\WPX\Result::failure('not_found', 'No such student.');
        return $__wpx_br1->is_ok() ? \Demo\WPX\Util::serialize($__wpx_br1->value()) : (function ($__wpx_r) { $__wpx_code = $__wpx_r->code() ?? 'error'; $__wpx_status = match ($__wpx_code) { 'validation_failed' => 400, 'not_found' => 404, 'db_error' => 500, 'transaction_failed' => 500, default => 400 }; return new \WP_Error($__wpx_code, $__wpx_r->message() ?? '', ['status' => $__wpx_status]); })($__wpx_br1);
    }
    return \Demo\WPX\Util::serialize(\Demo\Student::find($sid));
    return null;
}

// wpx: main.wpx decl 2
function __wpx_ep_perm_2(): bool
{
    return \current_user_can('edit_posts');
}
function __wpx_ep_post_2(\WP_REST_Request $__wpx_request): mixed
{
    $__wpx_url = $__wpx_request->get_url_params();
    // wpx: csrf core (comment only)
    $__wpx_raw0 = $__wpx_request->get_param('source');
    $source = $__wpx_raw0 === null ? 'web' : (\is_scalar($__wpx_raw0) ? (string) $__wpx_raw0 : null);
    if ($source === null) { return new \WP_Error('invalid_param', 'Invalid parameter.', ['status' => 400]); }
    $__wpx_raw = [];
    $__wpx_raw['name'] = \is_scalar($__wpx_request->get_param('name')) ? (string) $__wpx_request->get_param('name') : '';
    $__wpx_raw['email'] = \is_scalar($__wpx_request->get_param('email')) ? (string) $__wpx_request->get_param('email') : '';
    $__wpx_raw['name'] = \trim($__wpx_raw['name']);
    $__wpx_raw['name'] = \strip_tags($__wpx_raw['name']);
    $__wpx_raw['email'] = \mb_strtolower($__wpx_raw['email']);
    $__wpx_raw['email'] = \trim($__wpx_raw['email']);
    $__wpx_errors = [];
    if ($__wpx_raw['name'] === '') { $__wpx_errors['name'][] = 'name is required.'; }
    $__wpx_len = \mb_strlen($__wpx_raw['name']); if ($__wpx_len < 2 || $__wpx_len > 100) { $__wpx_errors['name'][] = 'name must be between 2 and 100 characters.'; }
    if ($__wpx_raw['email'] === '') { $__wpx_errors['email'][] = 'email is required.'; }
    if (\filter_var($__wpx_raw['email'], \FILTER_VALIDATE_EMAIL) === false) { $__wpx_errors['email'][] = 'email must be a valid email address.'; }
    if ($__wpx_errors) { return new \WP_Error('validation_failed', 'Validation failed.', ['status' => 400, 'fields' => $__wpx_errors]); }
    $__wpx_validated = ['name' => $__wpx_raw['name'], 'email' => $__wpx_raw['email']];
    $__wpx_br1 = \Demo\Student::create($__wpx_validated);
    return $__wpx_br1->is_ok() ? \Demo\WPX\Util::serialize($__wpx_br1->value()) : (function ($__wpx_r) { $__wpx_code = $__wpx_r->code() ?? 'error'; $__wpx_status = match ($__wpx_code) { 'validation_failed' => 400, 'not_found' => 404, 'db_error' => 500, 'transaction_failed' => 500, default => 400 }; return new \WP_Error($__wpx_code, $__wpx_r->message() ?? '', ['status' => $__wpx_status]); })($__wpx_br1);
    return null;
}

// wpx: main.wpx decl 3
function __wpx_ep_perm_3(): bool
{
    return true;
}
function __wpx_ep_delete_3(\WP_REST_Request $__wpx_request): mixed
{
    $__wpx_url = $__wpx_request->get_url_params();
    $id = (string) ($__wpx_url['id'] ?? '');
    // wpx: csrf core (comment only)
    return \Demo\WPX\Util::serialize(['deleted' => $id]);
    return null;
}

