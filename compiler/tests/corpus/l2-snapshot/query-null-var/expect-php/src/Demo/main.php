<?php
declare(strict_types=1);

namespace Demo;

// wpx: main.wpx decl 0
final class Item
{
    public int $id;
    public string $name;
    public ?string $note;
    public int $qty;
    public function __construct(int $id = 0, string $name = '', ?string $note = null, int $qty = 0)
    {
        $this->id = $id;
        $this->name = $name;
        $this->note = $note;
        $this->qty = $qty;
    }
    public function toArray(): array
    {
        return ['id' => $this->id, 'name' => $this->name, 'note' => $this->note, 'qty' => $this->qty];
    }
    public static function fromRow(array $row): static
    {
        $o = (new \ReflectionClass(static::class))->newInstanceWithoutConstructor();
        $o->id = (int)(($row['id'] ?? null));
        $o->name = (string)(($row['name'] ?? null));
        $o->note = (($row['note'] ?? null) === null ? null : (string)(($row['note'] ?? null)));
        $o->qty = (int)(($row['qty'] ?? null));
        return $o;
    }
    public static function find(int $id): ?static
    {
        global $wpdb;
        $row = $wpdb->get_row($wpdb->prepare("SELECT `id`, `name`, `note`, `qty` FROM {$wpdb->prefix}items WHERE `id` = %d", $id), ARRAY_A);
        return $row === null ? null : static::fromRow($row);
    }
    public static function findOrFail(int $id): \Demo\WPX\Result
    {
        $row = static::find($id);
        return $row === null ? \Demo\WPX\Result::failure('not_found', 'Item not found.') : \Demo\WPX\Result::success($row);
    }
    public static function lock(int $id): \Demo\WPX\Result
    {
        global $wpdb;
        $row = $wpdb->get_row($wpdb->prepare("SELECT `id`, `name`, `note`, `qty` FROM {$wpdb->prefix}items WHERE `id` = %d FOR UPDATE", $id), ARRAY_A);
        return $row === null ? \Demo\WPX\Result::failure('not_found', 'Item not found.') : \Demo\WPX\Result::success(static::fromRow($row));
    }
    public static function refreshById(int $id): \Demo\WPX\Result
    {
        global $wpdb;
        $row = $wpdb->get_row($wpdb->prepare("SELECT `id`, `name`, `note`, `qty` FROM {$wpdb->prefix}items WHERE `id` = %d", $id), ARRAY_A);
        return $row === null ? \Demo\WPX\Result::failure('not_found', 'Item not found.') : \Demo\WPX\Result::success();
    }
    public function refresh(): \Demo\WPX\Result
    {
        global $wpdb;
        $row = $wpdb->get_row($wpdb->prepare("SELECT `id`, `name`, `note`, `qty` FROM {$wpdb->prefix}items WHERE `id` = %d", $this->id), ARRAY_A);
        if ($row === null) { return \Demo\WPX\Result::failure('not_found', 'Item not found.'); }
        $fresh = static::fromRow($row);
        $this->id = $fresh->id;
        $this->name = $fresh->name;
        $this->note = $fresh->note;
        $this->qty = $fresh->qty;
        return \Demo\WPX\Result::success();
    }
    public function save(): \Demo\WPX\Result
    {
        global $wpdb;
        $__wpx_sets = []; $__wpx_params = [];
        $__wpx_sets[] = '`name` = %s'; $__wpx_params[] = $this->name;
        if ($this->note !== null) { $__wpx_sets[] = '`note` = %s'; $__wpx_params[] = $this->note; } else { $__wpx_sets[] = '`note` = NULL'; }
        $__wpx_sets[] = '`qty` = %d'; $__wpx_params[] = $this->qty;
        $__wpx_params[] = $this->id;
        $__wpx_ok = $wpdb->query($wpdb->prepare("UPDATE {$wpdb->prefix}items SET " . \implode(', ', $__wpx_sets) . " WHERE `id` = %d", ...$__wpx_params));
        return $__wpx_ok === false ? \Demo\WPX\Result::failure('db_error', 'Database write failed.') : \Demo\WPX\Result::success();
    }
    public static function create(array $__wpx_r): \Demo\WPX\Result
    {
        global $wpdb;
        $__wpx_v = [];
        if (\array_key_exists('name', $__wpx_r)) { $__wpx_v['name'] = $__wpx_r['name']; }
        if (\array_key_exists('note', $__wpx_r)) { $__wpx_v['note'] = $__wpx_r['note']; }
        elseif (true) { $__wpx_v['note'] = null; }
        if (\array_key_exists('qty', $__wpx_r)) { $__wpx_v['qty'] = $__wpx_r['qty']; }
        $__wpx_cols = []; $__wpx_ph = []; $__wpx_params = [];
        $__wpx_cols[] = '`name`'; $__wpx_ph[] = '%s'; $__wpx_params[] = $__wpx_v['name'];
        if ($__wpx_v['note'] !== null) { $__wpx_cols[] = '`note`'; $__wpx_ph[] = '%s'; $__wpx_params[] = $__wpx_v['note']; }
        $__wpx_cols[] = '`qty`'; $__wpx_ph[] = '%d'; $__wpx_params[] = $__wpx_v['qty'];
        $__wpx_sql = \implode(', ', $__wpx_cols) === '' ? "INSERT INTO {$wpdb->prefix}items () VALUES ()" : "INSERT INTO {$wpdb->prefix}items (" . \implode(', ', $__wpx_cols) . ") VALUES (" . \implode(', ', $__wpx_ph) . ")";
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
        $cols = $q->select !== null ? \implode(', ', \array_map(static fn($c) => '`' . $c . '`', $q->select)) : '`id`, `name`, `note`, `qty`';
        $sql = "SELECT $cols FROM {$wpdb->prefix}items";
        $sql .= $where;
        $orderParts = [];
        foreach ($q->orders as $o) { $orderParts[] = '`' . $o['field'] . '` ' . $o['dir']; }
        $orderParts[] = '`id` ASC';
        $sql .= ' ORDER BY ' . \implode(', ', $orderParts);
        if ($q->limit !== null) { $sql .= ' LIMIT %d'; $params[] = $q->limit; if ($q->offset > 0) { $sql .= ' OFFSET %d'; $params[] = $q->offset; } }
        $rows = $wpdb->get_results($wpdb->prepare($sql, ...$params), ARRAY_A) ?: [];
        $__wpx_casts = ['id' => static fn($v) => (int)($v), 'name' => static fn($v) => (string)($v), 'note' => static fn($v) => ($v === null ? null : (string)($v)), 'qty' => static fn($v) => (int)($v)];
        if ($q->select !== null) { foreach ($rows as &$__wpx_r) { foreach ($__wpx_r as $__wpx_k => $__wpx_v) { if (isset($__wpx_casts[$__wpx_k])) { $__wpx_r[$__wpx_k] = $__wpx_casts[$__wpx_k]($__wpx_v); } } } unset($__wpx_r); return $rows; }
        return \array_map(static fn($r) => static::fromRow($r), $rows);
    }
    public static function count(\Demo\WPX\Query $q): int
    {
        global $wpdb;
        [$where, $params] = static::buildWhere($q);
        $sql = "SELECT COUNT(*) FROM {$wpdb->prefix}items" . $where;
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
    $__wpx_raw0 = $__wpx_request->get_param('note');
    $note = $__wpx_raw0 === null ? null : (\is_scalar($__wpx_raw0) ? (string) $__wpx_raw0 : null);
    $__wpx_raw1 = $__wpx_request->get_param('min_qty');
    $min_qty = $__wpx_raw1 === null ? 0 : (\filter_var($__wpx_raw1, \FILTER_VALIDATE_INT) === false ? null : (int) $__wpx_raw1);
    if ($min_qty === null) { return new \WP_Error('invalid_param', 'Invalid parameter.', ['status' => 400]); }
    $__wpx_q3 = \Demo\WPX\Query::make(\Demo\Item::class)->where((($__wpx_pv2 = $note) === null ? "`note` IS NULL" : "`note` = %s"), ($__wpx_pv2 === null ? [] : [$__wpx_pv2]))->where("`qty` >= %d", [$min_qty])->limit(10);
    return \Demo\WPX\Util::serialize(\Demo\Item::fetch($__wpx_q3));
    return null;
}

