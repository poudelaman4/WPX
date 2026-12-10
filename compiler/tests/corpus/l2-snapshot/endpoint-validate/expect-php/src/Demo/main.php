<?php
declare(strict_types=1);

namespace Demo;

// wpx: main.wpx decl 0
final class Student
{
    public int $id;
    public string $name;
    public string $email;
    public string $code;
    public string $bio;
    public function __construct(int $id = 0, string $name = '', string $email = '', string $code = '', string $bio = '')
    {
        $this->id = $id;
        $this->name = $name;
        $this->email = $email;
        $this->code = $code;
        $this->bio = $bio;
    }
    public function toArray(): array
    {
        return ['id' => $this->id, 'name' => $this->name, 'email' => $this->email, 'code' => $this->code, 'bio' => $this->bio];
    }
    public static function fromRow(array $row): static
    {
        $o = (new \ReflectionClass(static::class))->newInstanceWithoutConstructor();
        $o->id = (int)(($row['id'] ?? null));
        $o->name = (string)(($row['name'] ?? null));
        $o->email = (string)(($row['email'] ?? null));
        $o->code = (string)(($row['code'] ?? null));
        $o->bio = (string)(($row['bio'] ?? null));
        return $o;
    }
    public static function find(int $id): ?static
    {
        global $wpdb;
        $row = $wpdb->get_row($wpdb->prepare("SELECT `id`, `name`, `email`, `code`, `bio` FROM {$wpdb->prefix}students WHERE `id` = %d", $id), ARRAY_A);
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
        $row = $wpdb->get_row($wpdb->prepare("SELECT `id`, `name`, `email`, `code`, `bio` FROM {$wpdb->prefix}students WHERE `id` = %d FOR UPDATE", $id), ARRAY_A);
        return $row === null ? \Demo\WPX\Result::failure('not_found', 'Student not found.') : \Demo\WPX\Result::success(static::fromRow($row));
    }
    public static function refreshById(int $id): \Demo\WPX\Result
    {
        global $wpdb;
        $row = $wpdb->get_row($wpdb->prepare("SELECT `id`, `name`, `email`, `code`, `bio` FROM {$wpdb->prefix}students WHERE `id` = %d", $id), ARRAY_A);
        return $row === null ? \Demo\WPX\Result::failure('not_found', 'Student not found.') : \Demo\WPX\Result::success();
    }
    public function refresh(): \Demo\WPX\Result
    {
        global $wpdb;
        $row = $wpdb->get_row($wpdb->prepare("SELECT `id`, `name`, `email`, `code`, `bio` FROM {$wpdb->prefix}students WHERE `id` = %d", $this->id), ARRAY_A);
        if ($row === null) { return \Demo\WPX\Result::failure('not_found', 'Student not found.'); }
        $fresh = static::fromRow($row);
        $this->id = $fresh->id;
        $this->name = $fresh->name;
        $this->email = $fresh->email;
        $this->code = $fresh->code;
        $this->bio = $fresh->bio;
        return \Demo\WPX\Result::success();
    }
    public function save(): \Demo\WPX\Result
    {
        global $wpdb;
        $__wpx_ok = $wpdb->query($wpdb->prepare("UPDATE {$wpdb->prefix}students SET `name` = %s, `email` = %s, `code` = %s, `bio` = %s WHERE `id` = %d", $this->name, $this->email, $this->code, $this->bio, $this->id));
        return $__wpx_ok === false ? \Demo\WPX\Result::failure('db_error', 'Database write failed.') : \Demo\WPX\Result::success();
    }
    public static function create(array $__wpx_r): \Demo\WPX\Result
    {
        global $wpdb;
        $__wpx_v = [];
        if (\array_key_exists('name', $__wpx_r)) { $__wpx_v['name'] = $__wpx_r['name']; }
        if (\array_key_exists('email', $__wpx_r)) { $__wpx_v['email'] = $__wpx_r['email']; }
        if (\array_key_exists('code', $__wpx_r)) { $__wpx_v['code'] = $__wpx_r['code']; }
        if (\array_key_exists('bio', $__wpx_r)) { $__wpx_v['bio'] = $__wpx_r['bio']; }
        $__wpx_ok = $wpdb->query($wpdb->prepare("INSERT INTO {$wpdb->prefix}students (`name`, `email`, `code`, `bio`) VALUES (%s, %s, %s, %s)", $__wpx_v['name'], $__wpx_v['email'], $__wpx_v['code'], $__wpx_v['bio']));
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
        $cols = $q->select !== null ? \implode(', ', \array_map(static fn($c) => '`' . $c . '`', $q->select)) : '`id`, `name`, `email`, `code`, `bio`';
        $sql = "SELECT $cols FROM {$wpdb->prefix}students";
        $sql .= $where;
        $orderParts = [];
        foreach ($q->orders as $o) { $orderParts[] = '`' . $o['field'] . '` ' . $o['dir']; }
        $orderParts[] = '`id` ASC';
        $sql .= ' ORDER BY ' . \implode(', ', $orderParts);
        if ($q->limit !== null) { $sql .= ' LIMIT %d'; $params[] = $q->limit; if ($q->offset > 0) { $sql .= ' OFFSET %d'; $params[] = $q->offset; } }
        $rows = $wpdb->get_results($wpdb->prepare($sql, ...$params), ARRAY_A) ?: [];
        $__wpx_casts = ['id' => static fn($v) => (int)($v), 'name' => static fn($v) => (string)($v), 'email' => static fn($v) => (string)($v), 'code' => static fn($v) => (string)($v), 'bio' => static fn($v) => (string)($v)];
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
function __wpx_ep_post_1(\WP_REST_Request $__wpx_request): mixed
{
    $__wpx_url = $__wpx_request->get_url_params();
    // wpx: csrf core (comment only)
    $__wpx_raw = [];
    $__wpx_raw['name'] = \is_scalar($__wpx_request->get_param('name')) ? (string) $__wpx_request->get_param('name') : '';
    $__wpx_raw['email'] = \is_scalar($__wpx_request->get_param('email')) ? (string) $__wpx_request->get_param('email') : '';
    $__wpx_raw['code'] = \is_scalar($__wpx_request->get_param('code')) ? (string) $__wpx_request->get_param('code') : '';
    $__wpx_raw['bio'] = \is_scalar($__wpx_request->get_param('bio')) ? (string) $__wpx_request->get_param('bio') : '';
    $__wpx_raw['name'] = \trim($__wpx_raw['name']);
    $__wpx_raw['name'] = \strip_tags($__wpx_raw['name']);
    $__wpx_raw['email'] = \mb_strtolower($__wpx_raw['email']);
    $__wpx_raw['email'] = \trim($__wpx_raw['email']);
    $__wpx_raw['code'] = \mb_strtoupper($__wpx_raw['code']);
    $__wpx_raw['code'] = \trim($__wpx_raw['code']);
    $__wpx_raw['bio'] = \sanitize_text_field($__wpx_raw['bio']);
    $__wpx_errors = [];
    if ($__wpx_raw['name'] === '') { $__wpx_errors['name'][] = 'name is required.'; }
    $__wpx_len = \mb_strlen($__wpx_raw['name']); if ($__wpx_len < 2 || $__wpx_len > 100) { $__wpx_errors['name'][] = 'name must be between 2 and 100 characters.'; }
    if ($__wpx_raw['email'] === '') { $__wpx_errors['email'][] = 'email is required.'; }
    if (\filter_var($__wpx_raw['email'], \FILTER_VALIDATE_EMAIL) === false) { $__wpx_errors['email'][] = 'email must be a valid email address.'; }
    if ($__wpx_raw['code'] === '') { $__wpx_errors['code'][] = 'code is required.'; }
    $__wpx_len = \mb_strlen($__wpx_raw['code']); if ($__wpx_len < 2 || $__wpx_len > 8) { $__wpx_errors['code'][] = 'code must be between 2 and 8 characters.'; }
    $__wpx_len = \mb_strlen($__wpx_raw['bio']); if ($__wpx_len < 0 || $__wpx_len > 500) { $__wpx_errors['bio'][] = 'bio must be between 0 and 500 characters.'; }
    if ($__wpx_errors) { return new \WP_Error('validation_failed', 'Validation failed.', ['status' => 400, 'fields' => $__wpx_errors]); }
    $__wpx_validated = ['name' => $__wpx_raw['name'], 'email' => $__wpx_raw['email'], 'code' => $__wpx_raw['code'], 'bio' => $__wpx_raw['bio']];
    $__wpx_br0 = \Demo\Student::create($__wpx_validated);
    return $__wpx_br0->is_ok() ? \Demo\WPX\Util::serialize($__wpx_br0->value()) : (function ($__wpx_r) { $__wpx_code = $__wpx_r->code() ?? 'error'; $__wpx_status = match ($__wpx_code) { 'validation_failed' => 400, 'not_found' => 404, 'db_error' => 500, 'transaction_failed' => 500, default => 400 }; return new \WP_Error($__wpx_code, $__wpx_r->message() ?? '', ['status' => $__wpx_status]); })($__wpx_br0);
    return null;
}

