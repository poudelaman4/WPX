<?php
declare(strict_types=1);

namespace Demo\WPX;

final class Query
{
    /** @var list<array{sql:string,params:array}> */
    public array $conditions = [];
    /** @var list<array{field:string,dir:string}> */
    public array $orders = [];
    /** @var list<string>|null */
    public ?array $select = null;
    public ?int $limit = null;
    public int $offset = 0;

    public function __construct(public string $modelClass)
    {
    }

    public static function make(string $modelClass): self
    {
        return new self($modelClass);
    }

    public function where(string $sql, array $params = []): self
    {
        $c = clone $this;
        $c->conditions[] = ['sql' => $sql, 'params' => $params];
        return $c;
    }

    public function select(array $cols): self
    {
        $c = clone $this;
        $c->select = $cols;
        return $c;
    }

    public function order(string $field, string $dir): self
    {
        $c = clone $this;
        $c->orders[] = ['field' => $field, 'dir' => \strtoupper($dir) === 'DESC' ? 'DESC' : 'ASC'];
        return $c;
    }

    public function page(int $page, int $perPage): self
    {
        $c = clone $this;
        $c->limit = \max(1, $perPage);
        $c->offset = (\max(1, $page) - 1) * $c->limit;
        return $c;
    }

    public function limit(int $n): self
    {
        $c = clone $this;
        $c->limit = \max(0, $n);
        return $c;
    }

    public function withoutPagination(): self
    {
        $c = clone $this;
        $c->limit = null;
        $c->offset = 0;
        return $c;
    }
}
