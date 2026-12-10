<?php
declare(strict_types=1);

namespace Demo;

// wpx: main.wpx decl 0
// wpx: postType note registered in bootstrap (span 1:212)

// wpx: main.wpx decl 1
final class Item
{
    public int $id;
    public string $name;
    public function __construct(int $id = 0, string $name = '')
    {
        $this->id = $id;
        $this->name = $name;
    }
    public function toArray(): array
    {
        return ['id' => $this->id, 'name' => $this->name];
    }
    public static function fromRow(array $row): static
    {
        $o = (new \ReflectionClass(static::class))->newInstanceWithoutConstructor();
        $o->id = (int)(($row['id'] ?? null));
        $o->name = (string)(($row['name'] ?? null));
        return $o;
    }
    public static function find(int $id): ?static
    {
        global $wpdb;
        $row = $wpdb->get_row($wpdb->prepare("SELECT `id`, `name` FROM {$wpdb->prefix}items WHERE `id` = %d", $id), ARRAY_A);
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
        $row = $wpdb->get_row($wpdb->prepare("SELECT `id`, `name` FROM {$wpdb->prefix}items WHERE `id` = %d FOR UPDATE", $id), ARRAY_A);
        return $row === null ? \Demo\WPX\Result::failure('not_found', 'Item not found.') : \Demo\WPX\Result::success(static::fromRow($row));
    }
    public static function refreshById(int $id): \Demo\WPX\Result
    {
        global $wpdb;
        $row = $wpdb->get_row($wpdb->prepare("SELECT `id`, `name` FROM {$wpdb->prefix}items WHERE `id` = %d", $id), ARRAY_A);
        return $row === null ? \Demo\WPX\Result::failure('not_found', 'Item not found.') : \Demo\WPX\Result::success();
    }
    public function refresh(): \Demo\WPX\Result
    {
        global $wpdb;
        $row = $wpdb->get_row($wpdb->prepare("SELECT `id`, `name` FROM {$wpdb->prefix}items WHERE `id` = %d", $this->id), ARRAY_A);
        if ($row === null) { return \Demo\WPX\Result::failure('not_found', 'Item not found.'); }
        $fresh = static::fromRow($row);
        $this->id = $fresh->id;
        $this->name = $fresh->name;
        return \Demo\WPX\Result::success();
    }
    public function save(): \Demo\WPX\Result
    {
        global $wpdb;
        $__wpx_ok = $wpdb->query($wpdb->prepare("UPDATE {$wpdb->prefix}items SET `name` = %s WHERE `id` = %d", $this->name, $this->id));
        return $__wpx_ok === false ? \Demo\WPX\Result::failure('db_error', 'Database write failed.') : \Demo\WPX\Result::success();
    }
    public static function create(array $__wpx_r): \Demo\WPX\Result
    {
        global $wpdb;
        $__wpx_v = [];
        if (\array_key_exists('name', $__wpx_r)) { $__wpx_v['name'] = $__wpx_r['name']; }
        $__wpx_ok = $wpdb->query($wpdb->prepare("INSERT INTO {$wpdb->prefix}items (`name`) VALUES (%s)", $__wpx_v['name']));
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
        $cols = $q->select !== null ? \implode(', ', \array_map(static fn($c) => '`' . $c . '`', $q->select)) : '`id`, `name`';
        $sql = "SELECT $cols FROM {$wpdb->prefix}items";
        $sql .= $where;
        $orderParts = [];
        foreach ($q->orders as $o) { $orderParts[] = '`' . $o['field'] . '` ' . $o['dir']; }
        $orderParts[] = '`id` ASC';
        $sql .= ' ORDER BY ' . \implode(', ', $orderParts);
        if ($q->limit !== null) { $sql .= ' LIMIT %d'; $params[] = $q->limit; if ($q->offset > 0) { $sql .= ' OFFSET %d'; $params[] = $q->offset; } }
        $rows = $wpdb->get_results($wpdb->prepare($sql, ...$params), ARRAY_A) ?: [];
        $__wpx_casts = ['id' => static fn($v) => (int)($v), 'name' => static fn($v) => (string)($v)];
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

// wpx: main.wpx decl 2
final class Note
{
    public int $id;
    public string $body;
    public function __construct(int $id = 0, string $body = '')
    {
        $this->id = $id;
        $this->body = $body;
    }
    public function toArray(): array
    {
        return ['id' => $this->id, 'body' => $this->body];
    }
    public static function fromRow(array $row): static
    {
        $o = (new \ReflectionClass(static::class))->newInstanceWithoutConstructor();
        $o->id = (int) ($row['id'] ?? 0);
        $o->body = (string)(($row['body'] ?? null));
        return $o;
    }
    public static function find(int $id): ?static
    {
        $post = \get_post($id);
        if ($post === null || $post->post_type !== 'note') { return null; }
        $meta = \get_post_meta($id);
        $o = (new \ReflectionClass(static::class))->newInstanceWithoutConstructor();
        $o->id = (int) $id;
        $o->body = $meta['body'] ?? (string)(($meta['body'][0] ?? ''));
        return $o;
    }
    public static function findOrFail(int $id): \Demo\WPX\Result
    {
        $row = static::find($id);
        return $row === null ? \Demo\WPX\Result::failure('not_found', 'Note not found.') : \Demo\WPX\Result::success($row);
    }
    public static function refreshById(int $id): \Demo\WPX\Result
    {
        return static::find($id) === null ? \Demo\WPX\Result::failure('not_found', 'Note not found.') : \Demo\WPX\Result::success();
    }
    public function refresh(): \Demo\WPX\Result
    {
        $fresh = static::find($this->id);
        if ($fresh === null) { return \Demo\WPX\Result::failure('not_found', 'Note not found.'); }
        $this->id = $fresh->id;
        $this->body = $fresh->body;
        return \Demo\WPX\Result::success();
    }
    public function save(): \Demo\WPX\Result
    {
        \update_post_meta($this->id, 'body', (string) $this->body);
        return \Demo\WPX\Result::success();
    }
    public static function create(array $__wpx_r): \Demo\WPX\Result
    {
        $__wpx_v = [];
        if (\array_key_exists('body', $__wpx_r)) { $__wpx_v['body'] = $__wpx_r['body']; }
        $__wpx_post_id = \wp_insert_post(['post_type' => 'note']);
        if (!$__wpx_post_id || \is_wp_error($__wpx_post_id)) { return \Demo\WPX\Result::failure('db_error', 'Database write failed.'); }
        \update_post_meta((int) $__wpx_post_id, 'body', (string) $__wpx_v['body']);
        $o = (new \ReflectionClass(static::class))->newInstanceWithoutConstructor();
        $o->id = (int) $__wpx_post_id;
        $o->body = $__wpx_v['body'];
        return \Demo\WPX\Result::success($o);
    }
}

