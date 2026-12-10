<?php
declare(strict_types=1);

namespace Demo;

// wpx: main.wpx decl 0
final class Account
{
    public int $id;
    public string $email;
    public string $name;
    public function __construct(int $id = 0, string $email = '', string $name = '')
    {
        $this->id = $id;
        $this->email = $email;
        $this->name = $name;
    }
    public function toArray(): array
    {
        return ['id' => $this->id, 'email' => $this->email, 'name' => $this->name];
    }
    public static function fromRow(array $row): static
    {
        $o = (new \ReflectionClass(static::class))->newInstanceWithoutConstructor();
        $o->id = (int)(($row['id'] ?? null));
        $o->email = (string)(($row['email'] ?? null));
        $o->name = (string)(($row['name'] ?? null));
        return $o;
    }
    private static function validateValues(array $v): ?string
    {
        $__wpx_s = (string) ($v['email'] ?? '');
        if ($__wpx_s === '') { return 'email'; }
        if (\filter_var($__wpx_s, \FILTER_VALIDATE_EMAIL) === false) { return 'email'; }
        $__wpx_s = (string) ($v['name'] ?? '');
        if ($__wpx_s === '') { return 'name'; }
        $__wpx_len = \mb_strlen($__wpx_s); if ($__wpx_len < 2 || $__wpx_len > 50) { return 'name'; }
        return null;
    }
    public static function find(int $id): ?static
    {
        global $wpdb;
        $row = $wpdb->get_row($wpdb->prepare("SELECT `id`, `email`, `name` FROM {$wpdb->prefix}accounts WHERE `id` = %d", $id), ARRAY_A);
        return $row === null ? null : static::fromRow($row);
    }
    public static function findOrFail(int $id): \Demo\WPX\Result
    {
        $row = static::find($id);
        return $row === null ? \Demo\WPX\Result::failure('not_found', 'Account not found.') : \Demo\WPX\Result::success($row);
    }
    public static function lock(int $id): \Demo\WPX\Result
    {
        global $wpdb;
        $row = $wpdb->get_row($wpdb->prepare("SELECT `id`, `email`, `name` FROM {$wpdb->prefix}accounts WHERE `id` = %d FOR UPDATE", $id), ARRAY_A);
        return $row === null ? \Demo\WPX\Result::failure('not_found', 'Account not found.') : \Demo\WPX\Result::success(static::fromRow($row));
    }
    public static function refreshById(int $id): \Demo\WPX\Result
    {
        global $wpdb;
        $row = $wpdb->get_row($wpdb->prepare("SELECT `id`, `email`, `name` FROM {$wpdb->prefix}accounts WHERE `id` = %d", $id), ARRAY_A);
        return $row === null ? \Demo\WPX\Result::failure('not_found', 'Account not found.') : \Demo\WPX\Result::success();
    }
    public function refresh(): \Demo\WPX\Result
    {
        global $wpdb;
        $row = $wpdb->get_row($wpdb->prepare("SELECT `id`, `email`, `name` FROM {$wpdb->prefix}accounts WHERE `id` = %d", $this->id), ARRAY_A);
        if ($row === null) { return \Demo\WPX\Result::failure('not_found', 'Account not found.'); }
        $fresh = static::fromRow($row);
        $this->id = $fresh->id;
        $this->email = $fresh->email;
        $this->name = $fresh->name;
        return \Demo\WPX\Result::success();
    }
    public function save(): \Demo\WPX\Result
    {
        global $wpdb;
        $__wpx_bad = static::validateValues($this->toArray());
        if ($__wpx_bad !== null) { return \Demo\WPX\Result::failure('validation_failed', $__wpx_bad . ' is invalid.'); }
        $__wpx_ok = $wpdb->query($wpdb->prepare("UPDATE {$wpdb->prefix}accounts SET `email` = %s, `name` = %s WHERE `id` = %d", $this->email, $this->name, $this->id));
        return $__wpx_ok === false ? \Demo\WPX\Result::failure('db_error', 'Database write failed.') : \Demo\WPX\Result::success();
    }
    public static function create(array $__wpx_r): \Demo\WPX\Result
    {
        global $wpdb;
        $__wpx_v = [];
        if (\array_key_exists('email', $__wpx_r)) { $__wpx_v['email'] = $__wpx_r['email']; }
        if (\array_key_exists('name', $__wpx_r)) { $__wpx_v['name'] = $__wpx_r['name']; }
        $__wpx_bad = static::validateValues($__wpx_v);
        if ($__wpx_bad !== null) { return \Demo\WPX\Result::failure('validation_failed', $__wpx_bad . ' is invalid.'); }
        $__wpx_ok = $wpdb->query($wpdb->prepare("INSERT INTO {$wpdb->prefix}accounts (`email`, `name`) VALUES (%s, %s)", $__wpx_v['email'], $__wpx_v['name']));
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
        $cols = $q->select !== null ? \implode(', ', \array_map(static fn($c) => '`' . $c . '`', $q->select)) : '`id`, `email`, `name`';
        $sql = "SELECT $cols FROM {$wpdb->prefix}accounts";
        $sql .= $where;
        $orderParts = [];
        foreach ($q->orders as $o) { $orderParts[] = '`' . $o['field'] . '` ' . $o['dir']; }
        $orderParts[] = '`id` ASC';
        $sql .= ' ORDER BY ' . \implode(', ', $orderParts);
        if ($q->limit !== null) { $sql .= ' LIMIT %d'; $params[] = $q->limit; if ($q->offset > 0) { $sql .= ' OFFSET %d'; $params[] = $q->offset; } }
        $rows = $wpdb->get_results($wpdb->prepare($sql, ...$params), ARRAY_A) ?: [];
        $__wpx_casts = ['id' => static fn($v) => (int)($v), 'email' => static fn($v) => (string)($v), 'name' => static fn($v) => (string)($v)];
        if ($q->select !== null) { foreach ($rows as &$__wpx_r) { foreach ($__wpx_r as $__wpx_k => $__wpx_v) { if (isset($__wpx_casts[$__wpx_k])) { $__wpx_r[$__wpx_k] = $__wpx_casts[$__wpx_k]($__wpx_v); } } } unset($__wpx_r); return $rows; }
        return \array_map(static fn($r) => static::fromRow($r), $rows);
    }
    public static function count(\Demo\WPX\Query $q): int
    {
        global $wpdb;
        [$where, $params] = static::buildWhere($q);
        $sql = "SELECT COUNT(*) FROM {$wpdb->prefix}accounts" . $where;
        return (int) $wpdb->get_var($wpdb->prepare($sql, ...$params));
    }
}

// wpx: main.wpx decl 1
function register_account(string $addr, string $display): \Demo\WPX\Result {
    $__wpx_r0 = \Demo\Account::create(['email' => $addr, 'name' => $display]);
    if (!$__wpx_r0->is_ok()) { return $__wpx_r0; }
    $account = $__wpx_r0->value();
    $account->name = $display;
    $__wpx_r1 = $account->save();
    if (!$__wpx_r1->is_ok()) { return $__wpx_r1; }
    $__wpx_r1->value();
    return \Demo\WPX\Result::success($account->email);
}

