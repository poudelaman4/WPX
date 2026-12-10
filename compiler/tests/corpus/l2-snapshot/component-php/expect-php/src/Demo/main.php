<?php
declare(strict_types=1);

namespace Demo;

// wpx: main.wpx decl 0
final class Student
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
        $row = $wpdb->get_row($wpdb->prepare("SELECT `id`, `name` FROM {$wpdb->prefix}students WHERE `id` = %d", $id), ARRAY_A);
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
        $row = $wpdb->get_row($wpdb->prepare("SELECT `id`, `name` FROM {$wpdb->prefix}students WHERE `id` = %d FOR UPDATE", $id), ARRAY_A);
        return $row === null ? \Demo\WPX\Result::failure('not_found', 'Student not found.') : \Demo\WPX\Result::success(static::fromRow($row));
    }
    public static function refreshById(int $id): \Demo\WPX\Result
    {
        global $wpdb;
        $row = $wpdb->get_row($wpdb->prepare("SELECT `id`, `name` FROM {$wpdb->prefix}students WHERE `id` = %d", $id), ARRAY_A);
        return $row === null ? \Demo\WPX\Result::failure('not_found', 'Student not found.') : \Demo\WPX\Result::success();
    }
    public function refresh(): \Demo\WPX\Result
    {
        global $wpdb;
        $row = $wpdb->get_row($wpdb->prepare("SELECT `id`, `name` FROM {$wpdb->prefix}students WHERE `id` = %d", $this->id), ARRAY_A);
        if ($row === null) { return \Demo\WPX\Result::failure('not_found', 'Student not found.'); }
        $fresh = static::fromRow($row);
        $this->id = $fresh->id;
        $this->name = $fresh->name;
        return \Demo\WPX\Result::success();
    }
    public function save(): \Demo\WPX\Result
    {
        global $wpdb;
        $__wpx_ok = $wpdb->query($wpdb->prepare("UPDATE {$wpdb->prefix}students SET `name` = %s WHERE `id` = %d", $this->name, $this->id));
        return $__wpx_ok === false ? \Demo\WPX\Result::failure('db_error', 'Database write failed.') : \Demo\WPX\Result::success();
    }
    public static function create(array $__wpx_r): \Demo\WPX\Result
    {
        global $wpdb;
        $__wpx_v = [];
        if (\array_key_exists('name', $__wpx_r)) { $__wpx_v['name'] = $__wpx_r['name']; }
        $__wpx_ok = $wpdb->query($wpdb->prepare("INSERT INTO {$wpdb->prefix}students (`name`) VALUES (%s)", $__wpx_v['name']));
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
        $sql = "SELECT $cols FROM {$wpdb->prefix}students";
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
        $sql = "SELECT COUNT(*) FROM {$wpdb->prefix}students" . $where;
        return (int) $wpdb->get_var($wpdb->prepare($sql, ...$params));
    }
}

// wpx: main.wpx decl 1
function __wpx_component_student_badge(\Demo\Student $student, string $level): string {
    $__wpx_out0 = '';
    $__wpx_out0 .= '<span';
    $__wpx_out0 .= ' class="' . \esc_attr(('badge' ?? '')) . '"';
    $__wpx_out0 .= '>';
    $__wpx_out0 .= \esc_html(($student->name ?? ''));
    $__wpx_out0 .= '</span>';
    return $__wpx_out0;
}

// wpx: main.wpx decl 2
function badge_for(\Demo\Student $s): string {
    return __wpx_component_student_badge($s, 'silver');
}

// wpx: main.wpx decl 3
function __wpx_admin_students(): void
{
    if (!\current_user_can('edit_posts')) { \wp_die('Forbidden', 403); }
    $__wpx_out0 = '';
    $__wpx_out0 .= '<table><tbody>';
    foreach (\Demo\Student::fetch(\Demo\WPX\Query::make(\Demo\Student::class)->limit(10)) as $s) {
        $__wpx_out0 .= '<tr>';
        $__wpx_out0 .= '<td';
        $__wpx_out0 .= '>';
        $__wpx_out0 .= __wpx_component_student_badge($s, 'gold');
        $__wpx_out0 .= '</td>';
        $__wpx_out0 .= '</tr>';
    }
    $__wpx_out0 .= '</tbody></table>';
    echo $__wpx_out0;
}

