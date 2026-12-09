pub fn helper_files(root: &str) -> Vec<(String, String)> {
    vec![
        ("wpx/vendor/Result.php".to_string(), result_php(root)),
        ("wpx/vendor/Decimal.php".to_string(), decimal_php(root)),
        ("wpx/vendor/Util.php".to_string(), util_php(root)),
        ("wpx/vendor/Query.php".to_string(), query_php(root)),
    ]
}

fn result_php(root: &str) -> String {
    format!(r##"<?php
declare(strict_types=1);

namespace {root}\WPX;

final class Result
{{
    private function __construct(
        private bool $ok,
        private mixed $value,
        private ?\WP_Error $error,
    ) {{
    }}

    public static function success(mixed $value = null): self
    {{
        return new self(true, $value, null);
    }}

    public static function failure(string $code, string $message): self
    {{
        return new self(false, null, new \WP_Error($code, $message));
    }}

    public function is_ok(): bool
    {{
        return $this->ok;
    }}

    public function value(): mixed
    {{
        return $this->value;
    }}

    public function error(): ?\WP_Error
    {{
        return $this->error;
    }}

    public function code(): ?string
    {{
        return $this->error?->get_error_code();
    }}

    public function message(): ?string
    {{
        return $this->error?->get_error_message();
    }}
}}
"##)
}

fn util_php(root: &str) -> String {
    format!(r##"<?php
declare(strict_types=1);

namespace {root}\WPX;

final class Util
{{
    public static function same(mixed $a, mixed $b): bool
    {{
        if (\is_array($a) && \is_array($b)) {{
            $aList = \array_is_list($a);
            $bList = \array_is_list($b);
            if ($aList !== $bList) {{
                return false;
            }}
            if ($aList) {{
                if (\count($a) !== \count($b)) {{
                    return false;
                }}
                foreach ($a as $i => $v) {{
                    if (!self::same($v, $b[$i])) {{
                        return false;
                    }}
                }}
                return true;
            }}
            $ka = \array_keys($a);
            $kb = \array_keys($b);
            \sort($ka);
            \sort($kb);
            if ($ka !== $kb) {{
                return false;
            }}
            foreach ($a as $k => $v) {{
                if (!self::same($v, $b[$k])) {{
                    return false;
                }}
            }}
            return true;
        }}
        if (\is_string($a) && \is_string($b) && \is_numeric($a) && \is_numeric($b)) {{
            return Decimal::eq($a, $b);
        }}
        return $a === $b;
    }}

    public static function contains(mixed $needle, array $haystack): bool
    {{
        foreach ($haystack as $item) {{
            if (self::same($needle, $item)) {{
                return true;
            }}
        }}
        return false;
    }}

    public static function slice(string $s, int $start, int $end): string
    {{
        $len = \mb_strlen($s);
        $start = \max(0, \min($start, $len));
        $end = \max(0, \min($end, $len));
        if ($end <= $start) {{
            return '';
        }}
        return \mb_substr($s, $start, $end - $start);
    }}

    public static function uuid(): string
    {{
        $b = \random_bytes(16);
        $b[6] = \chr((\ord($b[6]) & 0x0f) | 0x40);
        $b[8] = \chr((\ord($b[8]) & 0x3f) | 0x80);
        return \vsprintf('%s%s-%s-%s-%s-%s%s%s', \str_split(\bin2hex($b), 4));
    }}

    public static function serialize(mixed $value): mixed
    {{
        if (\is_object($value) && \method_exists($value, 'toArray')) {{
            $out = [];
            foreach ($value->toArray() as $k => $v) {{
                $out[$k] = self::serialize($v);
            }}
            return $out;
        }}
        if (\is_array($value)) {{
            $out = [];
            foreach ($value as $k => $v) {{
                $out[$k] = self::serialize($v);
            }}
            return $out;
        }}
        return $value;
    }}
}}
"##)
}

fn query_php(root: &str) -> String {
    format!(r##"<?php
declare(strict_types=1);

namespace {root}\WPX;

final class Query
{{
    /** @var list<array{{sql:string,params:array}}> */
    public array $conditions = [];
    /** @var list<array{{field:string,dir:string}}> */
    public array $orders = [];
    /** @var list<string>|null */
    public ?array $select = null;
    public ?int $limit = null;
    public int $offset = 0;

    public function __construct(public string $modelClass)
    {{
    }}

    public static function make(string $modelClass): self
    {{
        return new self($modelClass);
    }}

    public function where(string $sql, array $params = []): self
    {{
        $c = clone $this;
        $c->conditions[] = ['sql' => $sql, 'params' => $params];
        return $c;
    }}

    public function select(array $cols): self
    {{
        $c = clone $this;
        $c->select = $cols;
        return $c;
    }}

    public function order(string $field, string $dir): self
    {{
        $c = clone $this;
        $c->orders[] = ['field' => $field, 'dir' => \strtoupper($dir) === 'DESC' ? 'DESC' : 'ASC'];
        return $c;
    }}

    public function page(int $page, int $perPage): self
    {{
        $c = clone $this;
        $c->limit = \max(1, $perPage);
        $c->offset = (\max(1, $page) - 1) * $c->limit;
        return $c;
    }}

    public function limit(int $n): self
    {{
        $c = clone $this;
        $c->limit = \max(0, $n);
        return $c;
    }}

    public function withoutPagination(): self
    {{
        $c = clone $this;
        $c->limit = null;
        $c->offset = 0;
        return $c;
    }}
}}
"##)
}

fn decimal_php(root: &str) -> String {
    format!(r##"<?php
declare(strict_types=1);

namespace {root}\WPX;

final class Decimal
{{
    public static function parse(string $s): ?string
    {{
        $p = self::parts($s);
        if ($p === null) {{
            return null;
        }}
        return self::compose($p[0], $p[1], $p[2]);
    }}

    public static function from_int(int|string $v): string
    {{
        $p = self::parts((string) $v);
        if ($p === null) {{
            return '0';
        }}
        return self::compose($p[0], $p[1], 0);
    }}

    public static function round(string $s, int $scale): string
    {{
        $p = self::parts($s);
        if ($p === null) {{
            return '0';
        }}
        [$sign, $digits, $cur] = $p;
        if ($scale >= $cur) {{
            return self::compose($sign, $digits . \str_repeat('0', $scale - $cur), $scale);
        }}
        $drop = $cur - $scale;
        $keepLen = \strlen($digits) - $drop;
        if ($keepLen < 0) {{
            $keepLen = 0;
        }}
        $keep = $keepLen > 0 ? \substr($digits, 0, $keepLen) : '0';
        $firstDropped = $drop > 0 && $keepLen < \strlen($digits) ? (int) $digits[$keepLen] : 0;
        if ($firstDropped >= 5) {{
            $keep = self::addMag($keep === '' ? '0' : $keep, '1');
        }}
        if (\ltrim($keep, '0') === '') {{
            $sign = 1;
        }}
        return self::compose($sign, $keep === '' ? '0' : $keep, $scale);
    }}

    public static function add(string $a, string $b, ?int $scale = null): string
    {{
        return self::addSub($a, $b, 1, $scale);
    }}

    public static function sub(string $a, string $b, ?int $scale = null): string
    {{
        return self::addSub($a, $b, -1, $scale);
    }}

    public static function mul(string $a, string $b, ?int $scale = null): string
    {{
        [$sa, $da, $sca] = self::mustParts($a);
        [$sb, $db, $scb] = self::mustParts($b);
        $sign = $sa * $sb;
        $digits = self::mulMag($da, $db);
        $resultScale = $scale ?? ($sca + $scb);
        $natural = $sca + $scb;
        if ($natural > $resultScale) {{
            return self::round(self::compose($sign, $digits, $natural), $resultScale);
        }}
        if ($natural < $resultScale) {{
            $digits .= \str_repeat('0', $resultScale - $natural);
        }}
        return self::compose($sign, $digits, $resultScale);
    }}

    public static function div(string $a, string $b, ?int $scale = null): string
    {{
        [$sa, $da, $sca] = self::mustParts($a);
        [$sb, $db, $scb] = self::mustParts($b);
        if (\ltrim($db, '0') === '') {{
            throw new \DivisionByZeroError('WPX236: division by zero');
        }}
        $target = $scale ?? \max($sca, $scb);
        $exp = $target - $sca + $scb;
        $num = $da;
        $den = $db;
        if ($exp >= 0) {{
            $num .= \str_repeat('0', $exp);
        }} else {{
            $den .= \str_repeat('0', -$exp);
        }}
        [$q, $r] = self::divmodMag($num, $den);
        if ($r !== '0' && self::cmpMag(self::addMag($r, $r), $den) >= 0) {{
            $q = self::addMag($q, '1');
        }}
        $sign = $sa * $sb;
        if (\ltrim($q, '0') === '') {{
            $sign = 1;
        }}
        return self::compose($sign, $q, $target);
    }}

    public static function lt(string $a, string $b): bool {{ return self::compare($a, $b) < 0; }}
    public static function lte(string $a, string $b): bool {{ return self::compare($a, $b) <= 0; }}
    public static function gt(string $a, string $b): bool {{ return self::compare($a, $b) > 0; }}
    public static function gte(string $a, string $b): bool {{ return self::compare($a, $b) >= 0; }}
    public static function eq(string $a, string $b): bool {{ return self::compare($a, $b) === 0; }}
    public static function neq(string $a, string $b): bool {{ return self::compare($a, $b) !== 0; }}

    public static function compare(string $a, string $b): int
    {{
        [$sa, $da, $sca] = self::mustParts($a);
        [$sb, $db, $scb] = self::mustParts($b);
        $scale = \max($sca, $scb);
        $da .= \str_repeat('0', $scale - $sca);
        $db .= \str_repeat('0', $scale - $scb);
        if (\ltrim($da, '0') === '') {{ $sa = 1; }}
        if (\ltrim($db, '0') === '') {{ $sb = 1; }}
        if ($sa !== $sb) {{
            return $sa < $sb ? -1 : 1;
        }}
        $c = self::cmpMag($da, $db);
        return $sa > 0 ? $c : -$c;
    }}

    /** @return array{{0:int,1:string,2:int}}|null [sign, digits, scale] */
    private static function parts(string $s): ?array
    {{
        if (!\preg_match('/^([+-]?)(\d+)(?:\.(\d+))?$/', \trim($s), $m)) {{
            return null;
        }}
        $sign = ($m[1] ?? '') === '-' ? -1 : 1;
        $frac = $m[3] ?? '';
        $digits = \ltrim($m[2] . $frac, '0');
        if ($digits === '') {{
            $digits = '0';
            $sign = 1;
        }}
        return [$sign, $digits, \strlen($frac)];
    }}

    /** @return array{{0:int,1:string,2:int}} */
    private static function mustParts(string $s): array
    {{
        $p = self::parts($s);
        if ($p === null) {{
            return [1, '0', 0];
        }}
        return $p;
    }}

    private static function compose(int $sign, string $digits, int $scale): string
    {{
        $digits = \ltrim($digits, '0');
        if ($digits === '') {{
            $digits = '0';
            $sign = 1;
        }}
        if ($scale === 0) {{
            return ($sign < 0 ? '-' : '') . $digits;
        }}
        if (\strlen($digits) <= $scale) {{
            $digits = \str_repeat('0', $scale - \strlen($digits) + 1) . $digits;
        }}
        $int = \substr($digits, 0, \strlen($digits) - $scale);
        $frac = \substr($digits, \strlen($digits) - $scale);
        $int = \ltrim($int, '0');
        if ($int === '') {{
            $int = '0';
        }}
        return ($sign < 0 ? '-' : '') . $int . '.' . $frac;
    }}

    private static function addSub(string $a, string $b, int $flipB, ?int $scale): string
    {{
        [$sa, $da, $sca] = self::mustParts($a);
        [$sb, $db, $scb] = self::mustParts($b);
        $sb *= $flipB;
        $resultScale = $scale ?? \max($sca, $scb);
        $common = \max($sca, $scb, $resultScale);
        $da .= \str_repeat('0', $common - $sca);
        $db .= \str_repeat('0', $common - $scb);
        if (\ltrim($da, '0') === '') {{ $sa = 1; }}
        if (\ltrim($db, '0') === '') {{ $sb = 1; }}
        if ($sa === $sb) {{
            $digits = self::addMag($da, $db);
            $sign = $sa;
        }} else {{
            $c = self::cmpMag($da, $db);
            if ($c === 0) {{
                return self::compose(1, '0', $resultScale);
            }}
            if ($c > 0) {{
                $digits = self::subMag($da, $db);
                $sign = $sa;
            }} else {{
                $digits = self::subMag($db, $da);
                $sign = $sb;
            }}
        }}
        if (\ltrim($digits, '0') === '') {{
            $sign = 1;
        }}
        $natural = self::compose($sign, $digits, $common);
        if ($common > $resultScale) {{
            return self::round($natural, $resultScale);
        }}
        return $natural;
    }}

    private static function cmpMag(string $a, string $b): int
    {{
        $a = \ltrim($a, '0');
        $b = \ltrim($b, '0');
        if ($a === '') {{ $a = '0'; }}
        if ($b === '') {{ $b = '0'; }}
        if (\strlen($a) !== \strlen($b)) {{
            return \strlen($a) < \strlen($b) ? -1 : 1;
        }}
        if ($a === $b) {{
            return 0;
        }}
        return $a < $b ? -1 : 1;
    }}

    private static function addMag(string $a, string $b): string
    {{
        $i = \strlen($a) - 1;
        $j = \strlen($b) - 1;
        $carry = 0;
        $out = '';
        while ($i >= 0 || $j >= 0 || $carry > 0) {{
            $sum = $carry;
            if ($i >= 0) {{ $sum += (int) $a[$i--]; }}
            if ($j >= 0) {{ $sum += (int) $b[$j--]; }}
            $out = (string) ($sum % 10) . $out;
            $carry = \intdiv($sum, 10);
        }}
        $out = \ltrim($out, '0');
        return $out === '' ? '0' : $out;
    }}

    private static function subMag(string $a, string $b): string
    {{
        $i = \strlen($a) - 1;
        $j = \strlen($b) - 1;
        $borrow = 0;
        $out = '';
        while ($i >= 0) {{
            $d = (int) $a[$i--] - $borrow;
            if ($j >= 0) {{ $d -= (int) $b[$j--]; }}
            if ($d < 0) {{ $d += 10; $borrow = 1; }} else {{ $borrow = 0; }}
            $out = (string) $d . $out;
        }}
        $out = \ltrim($out, '0');
        return $out === '' ? '0' : $out;
    }}

    private static function mulMag(string $a, string $b): string
    {{
        if (\ltrim($a, '0') === '' || \ltrim($b, '0') === '') {{
            return '0';
        }}
        $la = \strlen($a);
        $lb = \strlen($b);
        $acc = \array_fill(0, $la + $lb, 0);
        for ($i = $la - 1; $i >= 0; $i--) {{
            for ($j = $lb - 1; $j >= 0; $j--) {{
                $acc[$i + $j + 1] += (int) $a[$i] * (int) $b[$j];
            }}
        }}
        for ($k = $la + $lb - 1; $k > 0; $k--) {{
            $acc[$k - 1] += \intdiv($acc[$k], 10);
            $acc[$k] %= 10;
        }}
        $out = '';
        foreach ($acc as $d) {{
            $out .= (string) $d;
        }}
        $out = \ltrim($out, '0');
        return $out === '' ? '0' : $out;
    }}

    /** @return array{{0:string,1:string}} [quotient digits, remainder digits] */
    private static function divmodMag(string $num, string $den): array
    {{
        $num = \ltrim($num, '0');
        if ($num === '') {{ $num = '0'; }}
        $quotient = '';
        $rem = '0';
        $len = \strlen($num);
        for ($i = 0; $i < $len; $i++) {{
            $rem = \ltrim($rem . $num[$i], '0');
            if ($rem === '') {{ $rem = '0'; }}
            $digit = 0;
            while (self::cmpMag($rem, $den) >= 0) {{
                $rem = self::subMag($rem, $den);
                $digit++;
            }}
            $quotient .= (string) $digit;
        }}
        $quotient = \ltrim($quotient, '0');
        if ($quotient === '') {{ $quotient = '0'; }}
        return [$quotient, $rem === '' ? '0' : $rem];
    }}
}}
"##)
}
