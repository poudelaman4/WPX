<?php
declare(strict_types=1);

namespace Demo;

// wpx: main.wpx decl 0
final class Student
{
    public int $id;
    public string $name;
    public string $email;
    public string $status;
    public string $balance;
    public string $bio_html;
    public string $created_at;
    public function __construct(int $id = 0, string $name = '', string $email = '', string $status = '', string $balance = '', string $bio_html = '', string $created_at = '')
    {
        $this->id = $id;
        $this->name = $name;
        $this->email = $email;
        $this->status = $status;
        $this->balance = $balance;
        $this->bio_html = $bio_html;
        $this->created_at = $created_at;
    }
    public function toArray(): array
    {
        return ['id' => $this->id, 'name' => $this->name, 'email' => $this->email, 'status' => $this->status, 'balance' => $this->balance, 'bio_html' => $this->bio_html, 'created_at' => $this->created_at];
    }
    public static function fromRow(array $row): static
    {
        $o = (new \ReflectionClass(static::class))->newInstanceWithoutConstructor();
        $o->id = (int)(($row['id'] ?? null));
        $o->name = (string)(($row['name'] ?? null));
        $o->email = (string)(($row['email'] ?? null));
        $o->status = (string)(($row['status'] ?? null));
        $o->balance = (string)(($row['balance'] ?? null));
        $o->bio_html = (string)(($row['bio_html'] ?? null));
        $o->created_at = (string)(($row['created_at'] ?? null));
        return $o;
    }
    public static function find(int $id): ?static
    {
        global $wpdb;
        $row = $wpdb->get_row($wpdb->prepare("SELECT `id`, `name`, `email`, `status`, `balance`, `bio_html`, `created_at` FROM {$wpdb->prefix}students WHERE `id` = %d", $id), ARRAY_A);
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
        $row = $wpdb->get_row($wpdb->prepare("SELECT `id`, `name`, `email`, `status`, `balance`, `bio_html`, `created_at` FROM {$wpdb->prefix}students WHERE `id` = %d FOR UPDATE", $id), ARRAY_A);
        return $row === null ? \Demo\WPX\Result::failure('not_found', 'Student not found.') : \Demo\WPX\Result::success(static::fromRow($row));
    }
    public static function refreshById(int $id): \Demo\WPX\Result
    {
        global $wpdb;
        $row = $wpdb->get_row($wpdb->prepare("SELECT `id`, `name`, `email`, `status`, `balance`, `bio_html`, `created_at` FROM {$wpdb->prefix}students WHERE `id` = %d", $id), ARRAY_A);
        return $row === null ? \Demo\WPX\Result::failure('not_found', 'Student not found.') : \Demo\WPX\Result::success();
    }
    public function refresh(): \Demo\WPX\Result
    {
        global $wpdb;
        $row = $wpdb->get_row($wpdb->prepare("SELECT `id`, `name`, `email`, `status`, `balance`, `bio_html`, `created_at` FROM {$wpdb->prefix}students WHERE `id` = %d", $this->id), ARRAY_A);
        if ($row === null) { return \Demo\WPX\Result::failure('not_found', 'Student not found.'); }
        $fresh = static::fromRow($row);
        $this->id = $fresh->id;
        $this->name = $fresh->name;
        $this->email = $fresh->email;
        $this->status = $fresh->status;
        $this->balance = $fresh->balance;
        $this->bio_html = $fresh->bio_html;
        $this->created_at = $fresh->created_at;
        return \Demo\WPX\Result::success();
    }
    public function save(): \Demo\WPX\Result
    {
        global $wpdb;
        $__wpx_ok = $wpdb->query($wpdb->prepare("UPDATE {$wpdb->prefix}students SET `name` = %s, `email` = %s, `status` = %s, `balance` = %s, `bio_html` = %s, `created_at` = %s WHERE `id` = %d", $this->name, $this->email, $this->status, $this->balance, $this->bio_html, $this->created_at, $this->id));
        return $__wpx_ok === false ? \Demo\WPX\Result::failure('db_error', 'Database write failed.') : \Demo\WPX\Result::success();
    }
    public static function create(array $__wpx_r): \Demo\WPX\Result
    {
        global $wpdb;
        $__wpx_v = [];
        if (\array_key_exists('name', $__wpx_r)) { $__wpx_v['name'] = $__wpx_r['name']; }
        if (\array_key_exists('email', $__wpx_r)) { $__wpx_v['email'] = $__wpx_r['email']; }
        if (\array_key_exists('status', $__wpx_r)) { $__wpx_v['status'] = $__wpx_r['status']; }
        if (\array_key_exists('balance', $__wpx_r)) { $__wpx_v['balance'] = $__wpx_r['balance']; }
        if (\array_key_exists('bio_html', $__wpx_r)) { $__wpx_v['bio_html'] = $__wpx_r['bio_html']; }
        if (\array_key_exists('created_at', $__wpx_r)) { $__wpx_v['created_at'] = $__wpx_r['created_at']; }
        $__wpx_ok = $wpdb->query($wpdb->prepare("INSERT INTO {$wpdb->prefix}students (`name`, `email`, `status`, `balance`, `bio_html`, `created_at`) VALUES (%s, %s, %s, %s, %s, %s)", $__wpx_v['name'], $__wpx_v['email'], $__wpx_v['status'], $__wpx_v['balance'], $__wpx_v['bio_html'], $__wpx_v['created_at']));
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
        $cols = $q->select !== null ? \implode(', ', \array_map(static fn($c) => '`' . $c . '`', $q->select)) : '`id`, `name`, `email`, `status`, `balance`, `bio_html`, `created_at`';
        $sql = "SELECT $cols FROM {$wpdb->prefix}students";
        $sql .= $where;
        $orderParts = [];
        foreach ($q->orders as $o) { $orderParts[] = '`' . $o['field'] . '` ' . $o['dir']; }
        $orderParts[] = '`id` ASC';
        $sql .= ' ORDER BY ' . \implode(', ', $orderParts);
        if ($q->limit !== null) { $sql .= ' LIMIT %d'; $params[] = $q->limit; if ($q->offset > 0) { $sql .= ' OFFSET %d'; $params[] = $q->offset; } }
        $rows = $wpdb->get_results($wpdb->prepare($sql, ...$params), ARRAY_A) ?: [];
        $__wpx_casts = ['id' => static fn($v) => (int)($v), 'name' => static fn($v) => (string)($v), 'email' => static fn($v) => (string)($v), 'status' => static fn($v) => (string)($v), 'balance' => static fn($v) => (string)($v), 'bio_html' => static fn($v) => (string)($v), 'created_at' => static fn($v) => (string)($v)];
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
    $__wpx_page_raw = $__wpx_request->get_param('page');
    if ($__wpx_page_raw === null) { $page = 1; } elseif (\filter_var($__wpx_page_raw, \FILTER_VALIDATE_INT) === false) { return new \WP_Error('invalid_param', 'Invalid parameter.', ['status' => 400]); } else { $page = \max(1, (int) $__wpx_page_raw); }
    $__wpx_pp_raw = $__wpx_request->get_param('per_page');
    if ($__wpx_pp_raw === null) { $per_page = 20; } elseif (\filter_var($__wpx_pp_raw, \FILTER_VALIDATE_INT) === false) { return new \WP_Error('invalid_param', 'Invalid parameter.', ['status' => 400]); } else { $per_page = \min(50, \max(1, (int) $__wpx_pp_raw)); }
    $__wpx_q0 = \Demo\WPX\Query::make(\Demo\Student::class)->where("`status` = %s", ['active'])->select(['id', 'name', 'email'])->order('created_at', 'desc')->page($page, $per_page);
    return ['items' => \Demo\WPX\Util::serialize(\Demo\Student::fetch($__wpx_q0)), 'page' => $page, 'per_page' => $per_page, 'total' => \Demo\Student::count($__wpx_q0->withoutPagination())];
    return null;
}

