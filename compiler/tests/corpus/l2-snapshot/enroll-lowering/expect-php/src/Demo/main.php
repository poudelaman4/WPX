<?php
declare(strict_types=1);

namespace Demo;

// wpx: main.wpx decl 0
final class Student
{
    public int $id;
    public string $balance;
    public function __construct(int $id = 0, string $balance = '')
    {
        $this->id = $id;
        $this->balance = $balance;
    }
    public function toArray(): array
    {
        return ['id' => $this->id, 'balance' => $this->balance];
    }
    public static function fromRow(array $row): static
    {
        $o = (new \ReflectionClass(static::class))->newInstanceWithoutConstructor();
        $o->id = (int)(($row['id'] ?? null));
        $o->balance = (string)(($row['balance'] ?? null));
        return $o;
    }
    public static function find(int $id): ?static
    {
        global $wpdb;
        $row = $wpdb->get_row($wpdb->prepare("SELECT `id`, `balance` FROM {$wpdb->prefix}students WHERE `id` = %d", $id), ARRAY_A);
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
        $row = $wpdb->get_row($wpdb->prepare("SELECT `id`, `balance` FROM {$wpdb->prefix}students WHERE `id` = %d FOR UPDATE", $id), ARRAY_A);
        return $row === null ? \Demo\WPX\Result::failure('not_found', 'Student not found.') : \Demo\WPX\Result::success(static::fromRow($row));
    }
    public static function refreshById(int $id): \Demo\WPX\Result
    {
        global $wpdb;
        $row = $wpdb->get_row($wpdb->prepare("SELECT `id`, `balance` FROM {$wpdb->prefix}students WHERE `id` = %d", $id), ARRAY_A);
        return $row === null ? \Demo\WPX\Result::failure('not_found', 'Student not found.') : \Demo\WPX\Result::success();
    }
    public function refresh(): \Demo\WPX\Result
    {
        global $wpdb;
        $row = $wpdb->get_row($wpdb->prepare("SELECT `id`, `balance` FROM {$wpdb->prefix}students WHERE `id` = %d", $this->id), ARRAY_A);
        if ($row === null) { return \Demo\WPX\Result::failure('not_found', 'Student not found.'); }
        $fresh = static::fromRow($row);
        $this->id = $fresh->id;
        $this->balance = $fresh->balance;
        return \Demo\WPX\Result::success();
    }
    public function save(): \Demo\WPX\Result
    {
        global $wpdb;
        $__wpx_ok = $wpdb->query($wpdb->prepare("UPDATE {$wpdb->prefix}students SET `balance` = %s WHERE `id` = %d", $this->balance, $this->id));
        return $__wpx_ok === false ? \Demo\WPX\Result::failure('db_error', 'Database write failed.') : \Demo\WPX\Result::success();
    }
    public static function create(array $__wpx_r): \Demo\WPX\Result
    {
        global $wpdb;
        $__wpx_v = [];
        if (\array_key_exists('balance', $__wpx_r)) { $__wpx_v['balance'] = $__wpx_r['balance']; }
        $__wpx_ok = $wpdb->query($wpdb->prepare("INSERT INTO {$wpdb->prefix}students (`balance`) VALUES (%s)", $__wpx_v['balance']));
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
        $cols = $q->select !== null ? \implode(', ', \array_map(static fn($c) => '`' . $c . '`', $q->select)) : '`id`, `balance`';
        $sql = "SELECT $cols FROM {$wpdb->prefix}students";
        $sql .= $where;
        $orderParts = [];
        foreach ($q->orders as $o) { $orderParts[] = '`' . $o['field'] . '` ' . $o['dir']; }
        $orderParts[] = '`id` ASC';
        $sql .= ' ORDER BY ' . \implode(', ', $orderParts);
        if ($q->limit !== null) { $sql .= ' LIMIT %d'; $params[] = $q->limit; if ($q->offset > 0) { $sql .= ' OFFSET %d'; $params[] = $q->offset; } }
        $rows = $wpdb->get_results($wpdb->prepare($sql, ...$params), ARRAY_A) ?: [];
        $__wpx_casts = ['id' => static fn($v) => (int)($v), 'balance' => static fn($v) => (string)($v)];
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
final class Course
{
    public int $id;
    public string $fee;
    public function __construct(int $id = 0, string $fee = '')
    {
        $this->id = $id;
        $this->fee = $fee;
    }
    public function toArray(): array
    {
        return ['id' => $this->id, 'fee' => $this->fee];
    }
    public static function fromRow(array $row): static
    {
        $o = (new \ReflectionClass(static::class))->newInstanceWithoutConstructor();
        $o->id = (int)(($row['id'] ?? null));
        $o->fee = (string)(($row['fee'] ?? null));
        return $o;
    }
    public static function find(int $id): ?static
    {
        global $wpdb;
        $row = $wpdb->get_row($wpdb->prepare("SELECT `id`, `fee` FROM {$wpdb->prefix}courses WHERE `id` = %d", $id), ARRAY_A);
        return $row === null ? null : static::fromRow($row);
    }
    public static function findOrFail(int $id): \Demo\WPX\Result
    {
        $row = static::find($id);
        return $row === null ? \Demo\WPX\Result::failure('not_found', 'Course not found.') : \Demo\WPX\Result::success($row);
    }
    public static function lock(int $id): \Demo\WPX\Result
    {
        global $wpdb;
        $row = $wpdb->get_row($wpdb->prepare("SELECT `id`, `fee` FROM {$wpdb->prefix}courses WHERE `id` = %d FOR UPDATE", $id), ARRAY_A);
        return $row === null ? \Demo\WPX\Result::failure('not_found', 'Course not found.') : \Demo\WPX\Result::success(static::fromRow($row));
    }
    public static function refreshById(int $id): \Demo\WPX\Result
    {
        global $wpdb;
        $row = $wpdb->get_row($wpdb->prepare("SELECT `id`, `fee` FROM {$wpdb->prefix}courses WHERE `id` = %d", $id), ARRAY_A);
        return $row === null ? \Demo\WPX\Result::failure('not_found', 'Course not found.') : \Demo\WPX\Result::success();
    }
    public function refresh(): \Demo\WPX\Result
    {
        global $wpdb;
        $row = $wpdb->get_row($wpdb->prepare("SELECT `id`, `fee` FROM {$wpdb->prefix}courses WHERE `id` = %d", $this->id), ARRAY_A);
        if ($row === null) { return \Demo\WPX\Result::failure('not_found', 'Course not found.'); }
        $fresh = static::fromRow($row);
        $this->id = $fresh->id;
        $this->fee = $fresh->fee;
        return \Demo\WPX\Result::success();
    }
    public function save(): \Demo\WPX\Result
    {
        global $wpdb;
        $__wpx_ok = $wpdb->query($wpdb->prepare("UPDATE {$wpdb->prefix}courses SET `fee` = %s WHERE `id` = %d", $this->fee, $this->id));
        return $__wpx_ok === false ? \Demo\WPX\Result::failure('db_error', 'Database write failed.') : \Demo\WPX\Result::success();
    }
    public static function create(array $__wpx_r): \Demo\WPX\Result
    {
        global $wpdb;
        $__wpx_v = [];
        if (\array_key_exists('fee', $__wpx_r)) { $__wpx_v['fee'] = $__wpx_r['fee']; }
        $__wpx_ok = $wpdb->query($wpdb->prepare("INSERT INTO {$wpdb->prefix}courses (`fee`) VALUES (%s)", $__wpx_v['fee']));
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
        $cols = $q->select !== null ? \implode(', ', \array_map(static fn($c) => '`' . $c . '`', $q->select)) : '`id`, `fee`';
        $sql = "SELECT $cols FROM {$wpdb->prefix}courses";
        $sql .= $where;
        $orderParts = [];
        foreach ($q->orders as $o) { $orderParts[] = '`' . $o['field'] . '` ' . $o['dir']; }
        $orderParts[] = '`id` ASC';
        $sql .= ' ORDER BY ' . \implode(', ', $orderParts);
        if ($q->limit !== null) { $sql .= ' LIMIT %d'; $params[] = $q->limit; if ($q->offset > 0) { $sql .= ' OFFSET %d'; $params[] = $q->offset; } }
        $rows = $wpdb->get_results($wpdb->prepare($sql, ...$params), ARRAY_A) ?: [];
        $__wpx_casts = ['id' => static fn($v) => (int)($v), 'fee' => static fn($v) => (string)($v)];
        if ($q->select !== null) { foreach ($rows as &$__wpx_r) { foreach ($__wpx_r as $__wpx_k => $__wpx_v) { if (isset($__wpx_casts[$__wpx_k])) { $__wpx_r[$__wpx_k] = $__wpx_casts[$__wpx_k]($__wpx_v); } } } unset($__wpx_r); return $rows; }
        return \array_map(static fn($r) => static::fromRow($r), $rows);
    }
    public static function count(\Demo\WPX\Query $q): int
    {
        global $wpdb;
        [$where, $params] = static::buildWhere($q);
        $sql = "SELECT COUNT(*) FROM {$wpdb->prefix}courses" . $where;
        return (int) $wpdb->get_var($wpdb->prepare($sql, ...$params));
    }
}

// wpx: main.wpx decl 2
final class Enrollment
{
    public int $id;
    public int $student;
    public int $course;
    public function __construct(int $id = 0, int $student = 0, int $course = 0)
    {
        $this->id = $id;
        $this->student = $student;
        $this->course = $course;
    }
    public function toArray(): array
    {
        return ['id' => $this->id, 'student' => $this->student, 'course' => $this->course];
    }
    public static function fromRow(array $row): static
    {
        $o = (new \ReflectionClass(static::class))->newInstanceWithoutConstructor();
        $o->id = (int)(($row['id'] ?? null));
        $o->student = (int)(($row['student'] ?? null));
        $o->course = (int)(($row['course'] ?? null));
        return $o;
    }
    public static function find(int $id): ?static
    {
        global $wpdb;
        $row = $wpdb->get_row($wpdb->prepare("SELECT `id`, `student`, `course` FROM {$wpdb->prefix}enrollments WHERE `id` = %d", $id), ARRAY_A);
        return $row === null ? null : static::fromRow($row);
    }
    public static function findOrFail(int $id): \Demo\WPX\Result
    {
        $row = static::find($id);
        return $row === null ? \Demo\WPX\Result::failure('not_found', 'Enrollment not found.') : \Demo\WPX\Result::success($row);
    }
    public static function lock(int $id): \Demo\WPX\Result
    {
        global $wpdb;
        $row = $wpdb->get_row($wpdb->prepare("SELECT `id`, `student`, `course` FROM {$wpdb->prefix}enrollments WHERE `id` = %d FOR UPDATE", $id), ARRAY_A);
        return $row === null ? \Demo\WPX\Result::failure('not_found', 'Enrollment not found.') : \Demo\WPX\Result::success(static::fromRow($row));
    }
    public static function refreshById(int $id): \Demo\WPX\Result
    {
        global $wpdb;
        $row = $wpdb->get_row($wpdb->prepare("SELECT `id`, `student`, `course` FROM {$wpdb->prefix}enrollments WHERE `id` = %d", $id), ARRAY_A);
        return $row === null ? \Demo\WPX\Result::failure('not_found', 'Enrollment not found.') : \Demo\WPX\Result::success();
    }
    public function refresh(): \Demo\WPX\Result
    {
        global $wpdb;
        $row = $wpdb->get_row($wpdb->prepare("SELECT `id`, `student`, `course` FROM {$wpdb->prefix}enrollments WHERE `id` = %d", $this->id), ARRAY_A);
        if ($row === null) { return \Demo\WPX\Result::failure('not_found', 'Enrollment not found.'); }
        $fresh = static::fromRow($row);
        $this->id = $fresh->id;
        $this->student = $fresh->student;
        $this->course = $fresh->course;
        return \Demo\WPX\Result::success();
    }
    public function save(): \Demo\WPX\Result
    {
        global $wpdb;
        $__wpx_ok = $wpdb->query($wpdb->prepare("UPDATE {$wpdb->prefix}enrollments SET `student` = %d, `course` = %d WHERE `id` = %d", $this->student, $this->course, $this->id));
        return $__wpx_ok === false ? \Demo\WPX\Result::failure('db_error', 'Database write failed.') : \Demo\WPX\Result::success();
    }
    public static function create(array $__wpx_r): \Demo\WPX\Result
    {
        global $wpdb;
        $__wpx_v = [];
        if (\array_key_exists('student', $__wpx_r)) { $__wpx_v['student'] = $__wpx_r['student']; }
        if (\array_key_exists('course', $__wpx_r)) { $__wpx_v['course'] = $__wpx_r['course']; }
        $__wpx_ok = $wpdb->query($wpdb->prepare("INSERT INTO {$wpdb->prefix}enrollments (`student`, `course`) VALUES (%d, %d)", $__wpx_v['student'], $__wpx_v['course']));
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
        $cols = $q->select !== null ? \implode(', ', \array_map(static fn($c) => '`' . $c . '`', $q->select)) : '`id`, `student`, `course`';
        $sql = "SELECT $cols FROM {$wpdb->prefix}enrollments";
        $sql .= $where;
        $orderParts = [];
        foreach ($q->orders as $o) { $orderParts[] = '`' . $o['field'] . '` ' . $o['dir']; }
        $orderParts[] = '`id` ASC';
        $sql .= ' ORDER BY ' . \implode(', ', $orderParts);
        if ($q->limit !== null) { $sql .= ' LIMIT %d'; $params[] = $q->limit; if ($q->offset > 0) { $sql .= ' OFFSET %d'; $params[] = $q->offset; } }
        $rows = $wpdb->get_results($wpdb->prepare($sql, ...$params), ARRAY_A) ?: [];
        $__wpx_casts = ['id' => static fn($v) => (int)($v), 'student' => static fn($v) => (int)($v), 'course' => static fn($v) => (int)($v)];
        if ($q->select !== null) { foreach ($rows as &$__wpx_r) { foreach ($__wpx_r as $__wpx_k => $__wpx_v) { if (isset($__wpx_casts[$__wpx_k])) { $__wpx_r[$__wpx_k] = $__wpx_casts[$__wpx_k]($__wpx_v); } } } unset($__wpx_r); return $rows; }
        return \array_map(static fn($r) => static::fromRow($r), $rows);
    }
    public static function count(\Demo\WPX\Query $q): int
    {
        global $wpdb;
        [$where, $params] = static::buildWhere($q);
        $sql = "SELECT COUNT(*) FROM {$wpdb->prefix}enrollments" . $where;
        return (int) $wpdb->get_var($wpdb->prepare($sql, ...$params));
    }
}

// wpx: main.wpx decl 3
function enroll(int $student_id, int $course_id): \Demo\WPX\Result {
    global $wpdb;
    $wpdb->query("START TRANSACTION"); // wpx: f1:572-1005
    $__wpx_outcome0 = (function () use ($course_id, $student_id) {
        global $wpdb;
        try {
            $__wpx_r1 = \Demo\Student::lock($student_id);
            if (!$__wpx_r1->is_ok()) { return ['rollback-result', $__wpx_r1]; }
            $student = $__wpx_r1->value();
            $__wpx_r2 = \Demo\Course::findOrFail($course_id);
            if (!$__wpx_r2->is_ok()) { return ['rollback-result', $__wpx_r2]; }
            $course = $__wpx_r2->value();
            if (\Demo\WPX\Decimal::lt($student->balance, $course->fee)) {
                return ['rollback-value', \Demo\WPX\Result::failure('insufficient_balance', 'Insufficient balance.')];
            }
            $student->balance = \Demo\WPX\Decimal::sub($student->balance, $course->fee, null);
            $__wpx_r3 = $student->save();
            if (!$__wpx_r3->is_ok()) { return ['rollback-result', $__wpx_r3]; }
            $__wpx_r3->value();
            $__wpx_r4 = \Demo\Enrollment::create(['student' => $student->id, 'course' => $course->id]);
            if (!$__wpx_r4->is_ok()) { return ['rollback-result', $__wpx_r4]; }
            $__wpx_r4->value();
            return ['commit', null];
        } catch (\Error $__wpx_e) {
            return ['rollback-rethrow', $__wpx_e];
        } catch (\Exception $__wpx_e) {
            \error_log('WPX transaction failed: ' . $__wpx_e->getMessage());
            return ['rollback-result', \Demo\WPX\Result::failure('transaction_failed', 'The transaction could not be completed.')];
        }
    })();
    if ($__wpx_outcome0[0] === 'commit') { $wpdb->query("COMMIT"); } else {
        $wpdb->query("ROLLBACK");
        if ($__wpx_outcome0[0] === 'rollback-rethrow') { throw $__wpx_outcome0[1]; }
        return $__wpx_outcome0[1];
    }
    return \Demo\WPX\Result::success((function () use ($course_id, $student_id) {
    $__wpx_r5 = \Demo\Enrollment::findOrFail($student_id);
    if (!$__wpx_r5->is_ok()) { return $__wpx_r5; }
    return $__wpx_r5->value();
})());
}

