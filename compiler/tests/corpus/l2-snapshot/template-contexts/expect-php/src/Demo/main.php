<?php
declare(strict_types=1);

namespace Demo;

// wpx: main.wpx decl 0
final class Page
{
    public int $id;
    public string $title;
    public string $url;
    public string $body;
    public function __construct(int $id = 0, string $title = '', string $url = '', string $body = '')
    {
        $this->id = $id;
        $this->title = $title;
        $this->url = $url;
        $this->body = $body;
    }
    public function toArray(): array
    {
        return ['id' => $this->id, 'title' => $this->title, 'url' => $this->url, 'body' => $this->body];
    }
    public static function fromRow(array $row): static
    {
        $o = (new \ReflectionClass(static::class))->newInstanceWithoutConstructor();
        $o->id = (int)(($row['id'] ?? null));
        $o->title = (string)(($row['title'] ?? null));
        $o->url = (string)(($row['url'] ?? null));
        $o->body = (string)(($row['body'] ?? null));
        return $o;
    }
    public static function find(int $id): ?static
    {
        global $wpdb;
        $row = $wpdb->get_row($wpdb->prepare("SELECT `id`, `title`, `url`, `body` FROM {$wpdb->prefix}pages WHERE `id` = %d", $id), ARRAY_A);
        return $row === null ? null : static::fromRow($row);
    }
    public static function findOrFail(int $id): \Demo\WPX\Result
    {
        $row = static::find($id);
        return $row === null ? \Demo\WPX\Result::failure('not_found', 'Page not found.') : \Demo\WPX\Result::success($row);
    }
    public static function lock(int $id): \Demo\WPX\Result
    {
        global $wpdb;
        $row = $wpdb->get_row($wpdb->prepare("SELECT `id`, `title`, `url`, `body` FROM {$wpdb->prefix}pages WHERE `id` = %d FOR UPDATE", $id), ARRAY_A);
        return $row === null ? \Demo\WPX\Result::failure('not_found', 'Page not found.') : \Demo\WPX\Result::success(static::fromRow($row));
    }
    public static function refreshById(int $id): \Demo\WPX\Result
    {
        global $wpdb;
        $row = $wpdb->get_row($wpdb->prepare("SELECT `id`, `title`, `url`, `body` FROM {$wpdb->prefix}pages WHERE `id` = %d", $id), ARRAY_A);
        return $row === null ? \Demo\WPX\Result::failure('not_found', 'Page not found.') : \Demo\WPX\Result::success();
    }
    public function refresh(): \Demo\WPX\Result
    {
        global $wpdb;
        $row = $wpdb->get_row($wpdb->prepare("SELECT `id`, `title`, `url`, `body` FROM {$wpdb->prefix}pages WHERE `id` = %d", $this->id), ARRAY_A);
        if ($row === null) { return \Demo\WPX\Result::failure('not_found', 'Page not found.'); }
        $fresh = static::fromRow($row);
        $this->id = $fresh->id;
        $this->title = $fresh->title;
        $this->url = $fresh->url;
        $this->body = $fresh->body;
        return \Demo\WPX\Result::success();
    }
    public function save(): \Demo\WPX\Result
    {
        global $wpdb;
        $__wpx_ok = $wpdb->query($wpdb->prepare("UPDATE {$wpdb->prefix}pages SET `title` = %s, `url` = %s, `body` = %s WHERE `id` = %d", $this->title, $this->url, $this->body, $this->id));
        return $__wpx_ok === false ? \Demo\WPX\Result::failure('db_error', 'Database write failed.') : \Demo\WPX\Result::success();
    }
    public static function create(array $__wpx_r): \Demo\WPX\Result
    {
        global $wpdb;
        $__wpx_v = [];
        if (\array_key_exists('title', $__wpx_r)) { $__wpx_v['title'] = $__wpx_r['title']; }
        if (\array_key_exists('url', $__wpx_r)) { $__wpx_v['url'] = $__wpx_r['url']; }
        if (\array_key_exists('body', $__wpx_r)) { $__wpx_v['body'] = $__wpx_r['body']; }
        $__wpx_ok = $wpdb->query($wpdb->prepare("INSERT INTO {$wpdb->prefix}pages (`title`, `url`, `body`) VALUES (%s, %s, %s)", $__wpx_v['title'], $__wpx_v['url'], $__wpx_v['body']));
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
        $cols = $q->select !== null ? \implode(', ', \array_map(static fn($c) => '`' . $c . '`', $q->select)) : '`id`, `title`, `url`, `body`';
        $sql = "SELECT $cols FROM {$wpdb->prefix}pages";
        $sql .= $where;
        $orderParts = [];
        foreach ($q->orders as $o) { $orderParts[] = '`' . $o['field'] . '` ' . $o['dir']; }
        $orderParts[] = '`id` ASC';
        $sql .= ' ORDER BY ' . \implode(', ', $orderParts);
        if ($q->limit !== null) { $sql .= ' LIMIT %d'; $params[] = $q->limit; if ($q->offset > 0) { $sql .= ' OFFSET %d'; $params[] = $q->offset; } }
        $rows = $wpdb->get_results($wpdb->prepare($sql, ...$params), ARRAY_A) ?: [];
        $__wpx_casts = ['id' => static fn($v) => (int)($v), 'title' => static fn($v) => (string)($v), 'url' => static fn($v) => (string)($v), 'body' => static fn($v) => (string)($v)];
        if ($q->select !== null) { foreach ($rows as &$__wpx_r) { foreach ($__wpx_r as $__wpx_k => $__wpx_v) { if (isset($__wpx_casts[$__wpx_k])) { $__wpx_r[$__wpx_k] = $__wpx_casts[$__wpx_k]($__wpx_v); } } } unset($__wpx_r); return $rows; }
        return \array_map(static fn($r) => static::fromRow($r), $rows);
    }
    public static function count(\Demo\WPX\Query $q): int
    {
        global $wpdb;
        [$where, $params] = static::buildWhere($q);
        $sql = "SELECT COUNT(*) FROM {$wpdb->prefix}pages" . $where;
        return (int) $wpdb->get_var($wpdb->prepare($sql, ...$params));
    }
}

// wpx: main.wpx decl 1
function __wpx_admin_pages(): void
{
    if (!\current_user_can('edit_posts')) { \wp_die('Forbidden', 403); }
    $__wpx_out0 = '';
    $__wpx_out0 .= '<p';
    $__wpx_out0 .= '>';
    $__wpx_out0 .= \esc_html(('All pages' ?? ''));
    $__wpx_out0 .= '</p>';
    $__wpx_out0 .= '<table><tbody>';
    foreach (\Demo\Page::fetch(\Demo\WPX\Query::make(\Demo\Page::class)->limit(10)) as $page) {
        $__wpx_out0 .= '<tr>';
        $__wpx_out0 .= '<td';
        $__wpx_out0 .= '>';
        $__wpx_out0 .= \esc_html(($page->title ?? ''));
        $__wpx_out0 .= '</td>';
        $__wpx_out0 .= '<td';
        $__wpx_out0 .= '>';
        $__wpx_out0 .= \esc_url(($page->url ?? ''));
        $__wpx_out0 .= '</td>';
        $__wpx_out0 .= '<td';
        $__wpx_out0 .= '>';
        $__wpx_out0 .= '<a';
        $__wpx_out0 .= ' href="' . \esc_attr(\esc_url(($page->url ?? ''))) . '"';
        $__wpx_out0 .= ' title="' . \esc_attr(($page->title ?? '')) . '"';
        $__wpx_out0 .= '>';
        $__wpx_out0 .= \esc_html(($page->title ?? ''));
        $__wpx_out0 .= '</a>';
        $__wpx_out0 .= '</td>';
        $__wpx_out0 .= '<td';
        $__wpx_out0 .= '>';
        $__wpx_out0 .= '<img';
        $__wpx_out0 .= ' src="' . \esc_attr(\esc_url(($page->url ?? ''))) . '"';
        $__wpx_out0 .= ' alt="' . \esc_attr(($page->title ?? '')) . '"';
        $__wpx_out0 .= '>';
        $__wpx_out0 .= '</td>';
        $__wpx_out0 .= '<td';
        $__wpx_out0 .= '>';
        $__wpx_out0 .= '<blockquote';
        $__wpx_out0 .= ' cite="' . \esc_attr(\esc_url(($page->url ?? ''))) . '"';
        $__wpx_out0 .= '>';
        $__wpx_out0 .= \esc_html(($page->title ?? ''));
        $__wpx_out0 .= '</blockquote>';
        $__wpx_out0 .= '</td>';
        $__wpx_out0 .= '<td';
        $__wpx_out0 .= '>';
        $__wpx_out0 .= $page->body;
        $__wpx_out0 .= '</td>';
        $__wpx_out0 .= '</tr>';
    }
    $__wpx_out0 .= '</tbody></table>';
    echo $__wpx_out0;
}

