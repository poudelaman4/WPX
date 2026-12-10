<?php
declare(strict_types=1);

namespace Demo\WPX;

final class Decimal
{
    public static function parse(string $s): ?string
    {
        $p = self::parts($s);
        if ($p === null) {
            return null;
        }
        return self::compose($p[0], $p[1], $p[2]);
    }

    public static function from_int(int|string $v): string
    {
        $p = self::parts((string) $v);
        if ($p === null) {
            return '0';
        }
        return self::compose($p[0], $p[1], 0);
    }

    public static function round(string $s, int $scale): string
    {
        $p = self::parts($s);
        if ($p === null) {
            return '0';
        }
        [$sign, $digits, $cur] = $p;
        if ($scale >= $cur) {
            return self::compose($sign, $digits . \str_repeat('0', $scale - $cur), $scale);
        }
        $drop = $cur - $scale;
        $keepLen = \strlen($digits) - $drop;
        if ($keepLen < 0) {
            $keepLen = 0;
        }
        $keep = $keepLen > 0 ? \substr($digits, 0, $keepLen) : '0';
        $firstDropped = $drop > 0 && $keepLen < \strlen($digits) ? (int) $digits[$keepLen] : 0;
        if ($firstDropped >= 5) {
            $keep = self::addMag($keep === '' ? '0' : $keep, '1');
        }
        if (\ltrim($keep, '0') === '') {
            $sign = 1;
        }
        return self::compose($sign, $keep === '' ? '0' : $keep, $scale);
    }

    public static function add(string $a, string $b, ?int $scale = null): string
    {
        return self::addSub($a, $b, 1, $scale);
    }

    public static function sub(string $a, string $b, ?int $scale = null): string
    {
        return self::addSub($a, $b, -1, $scale);
    }

    public static function mul(string $a, string $b, ?int $scale = null): string
    {
        [$sa, $da, $sca] = self::mustParts($a);
        [$sb, $db, $scb] = self::mustParts($b);
        $sign = $sa * $sb;
        $digits = self::mulMag($da, $db);
        $resultScale = $scale ?? ($sca + $scb);
        $natural = $sca + $scb;
        if ($natural > $resultScale) {
            return self::round(self::compose($sign, $digits, $natural), $resultScale);
        }
        if ($natural < $resultScale) {
            $digits .= \str_repeat('0', $resultScale - $natural);
        }
        return self::compose($sign, $digits, $resultScale);
    }

    public static function div(string $a, string $b, ?int $scale = null): string
    {
        [$sa, $da, $sca] = self::mustParts($a);
        [$sb, $db, $scb] = self::mustParts($b);
        if (\ltrim($db, '0') === '') {
            throw new \DivisionByZeroError('WPX236: division by zero');
        }
        $target = $scale ?? \max($sca, $scb);
        $exp = $target - $sca + $scb;
        $num = $da;
        $den = $db;
        if ($exp >= 0) {
            $num .= \str_repeat('0', $exp);
        } else {
            $den .= \str_repeat('0', -$exp);
        }
        [$q, $r] = self::divmodMag($num, $den);
        if ($r !== '0' && self::cmpMag(self::addMag($r, $r), $den) >= 0) {
            $q = self::addMag($q, '1');
        }
        $sign = $sa * $sb;
        if (\ltrim($q, '0') === '') {
            $sign = 1;
        }
        return self::compose($sign, $q, $target);
    }

    public static function lt(string $a, string $b): bool { return self::compare($a, $b) < 0; }
    public static function lte(string $a, string $b): bool { return self::compare($a, $b) <= 0; }
    public static function gt(string $a, string $b): bool { return self::compare($a, $b) > 0; }
    public static function gte(string $a, string $b): bool { return self::compare($a, $b) >= 0; }
    public static function eq(string $a, string $b): bool { return self::compare($a, $b) === 0; }
    public static function neq(string $a, string $b): bool { return self::compare($a, $b) !== 0; }

    public static function compare(string $a, string $b): int
    {
        [$sa, $da, $sca] = self::mustParts($a);
        [$sb, $db, $scb] = self::mustParts($b);
        $scale = \max($sca, $scb);
        $da .= \str_repeat('0', $scale - $sca);
        $db .= \str_repeat('0', $scale - $scb);
        if (\ltrim($da, '0') === '') { $sa = 1; }
        if (\ltrim($db, '0') === '') { $sb = 1; }
        if ($sa !== $sb) {
            return $sa < $sb ? -1 : 1;
        }
        $c = self::cmpMag($da, $db);
        return $sa > 0 ? $c : -$c;
    }

    /** @return array{0:int,1:string,2:int}|null [sign, digits, scale] */
    private static function parts(string $s): ?array
    {
        if (!\preg_match('/^([+-]?)(\d+)(?:\.(\d+))?$/', \trim($s), $m)) {
            return null;
        }
        $sign = ($m[1] ?? '') === '-' ? -1 : 1;
        $frac = $m[3] ?? '';
        $digits = \ltrim($m[2] . $frac, '0');
        if ($digits === '') {
            $digits = '0';
            $sign = 1;
        }
        return [$sign, $digits, \strlen($frac)];
    }

    /** @return array{0:int,1:string,2:int} */
    private static function mustParts(string $s): array
    {
        $p = self::parts($s);
        if ($p === null) {
            return [1, '0', 0];
        }
        return $p;
    }

    private static function compose(int $sign, string $digits, int $scale): string
    {
        $digits = \ltrim($digits, '0');
        if ($digits === '') {
            $digits = '0';
            $sign = 1;
        }
        if ($scale === 0) {
            return ($sign < 0 ? '-' : '') . $digits;
        }
        if (\strlen($digits) <= $scale) {
            $digits = \str_repeat('0', $scale - \strlen($digits) + 1) . $digits;
        }
        $int = \substr($digits, 0, \strlen($digits) - $scale);
        $frac = \substr($digits, \strlen($digits) - $scale);
        $int = \ltrim($int, '0');
        if ($int === '') {
            $int = '0';
        }
        return ($sign < 0 ? '-' : '') . $int . '.' . $frac;
    }

    private static function addSub(string $a, string $b, int $flipB, ?int $scale): string
    {
        [$sa, $da, $sca] = self::mustParts($a);
        [$sb, $db, $scb] = self::mustParts($b);
        $sb *= $flipB;
        $resultScale = $scale ?? \max($sca, $scb);
        $common = \max($sca, $scb, $resultScale);
        $da .= \str_repeat('0', $common - $sca);
        $db .= \str_repeat('0', $common - $scb);
        if (\ltrim($da, '0') === '') { $sa = 1; }
        if (\ltrim($db, '0') === '') { $sb = 1; }
        if ($sa === $sb) {
            $digits = self::addMag($da, $db);
            $sign = $sa;
        } else {
            $c = self::cmpMag($da, $db);
            if ($c === 0) {
                return self::compose(1, '0', $resultScale);
            }
            if ($c > 0) {
                $digits = self::subMag($da, $db);
                $sign = $sa;
            } else {
                $digits = self::subMag($db, $da);
                $sign = $sb;
            }
        }
        if (\ltrim($digits, '0') === '') {
            $sign = 1;
        }
        $natural = self::compose($sign, $digits, $common);
        if ($common > $resultScale) {
            return self::round($natural, $resultScale);
        }
        return $natural;
    }

    private static function cmpMag(string $a, string $b): int
    {
        $a = \ltrim($a, '0');
        $b = \ltrim($b, '0');
        if ($a === '') { $a = '0'; }
        if ($b === '') { $b = '0'; }
        if (\strlen($a) !== \strlen($b)) {
            return \strlen($a) < \strlen($b) ? -1 : 1;
        }
        if ($a === $b) {
            return 0;
        }
        return $a < $b ? -1 : 1;
    }

    private static function addMag(string $a, string $b): string
    {
        $i = \strlen($a) - 1;
        $j = \strlen($b) - 1;
        $carry = 0;
        $out = '';
        while ($i >= 0 || $j >= 0 || $carry > 0) {
            $sum = $carry;
            if ($i >= 0) { $sum += (int) $a[$i--]; }
            if ($j >= 0) { $sum += (int) $b[$j--]; }
            $out = (string) ($sum % 10) . $out;
            $carry = \intdiv($sum, 10);
        }
        $out = \ltrim($out, '0');
        return $out === '' ? '0' : $out;
    }

    private static function subMag(string $a, string $b): string
    {
        $i = \strlen($a) - 1;
        $j = \strlen($b) - 1;
        $borrow = 0;
        $out = '';
        while ($i >= 0) {
            $d = (int) $a[$i--] - $borrow;
            if ($j >= 0) { $d -= (int) $b[$j--]; }
            if ($d < 0) { $d += 10; $borrow = 1; } else { $borrow = 0; }
            $out = (string) $d . $out;
        }
        $out = \ltrim($out, '0');
        return $out === '' ? '0' : $out;
    }

    private static function mulMag(string $a, string $b): string
    {
        if (\ltrim($a, '0') === '' || \ltrim($b, '0') === '') {
            return '0';
        }
        $la = \strlen($a);
        $lb = \strlen($b);
        $acc = \array_fill(0, $la + $lb, 0);
        for ($i = $la - 1; $i >= 0; $i--) {
            for ($j = $lb - 1; $j >= 0; $j--) {
                $acc[$i + $j + 1] += (int) $a[$i] * (int) $b[$j];
            }
        }
        for ($k = $la + $lb - 1; $k > 0; $k--) {
            $acc[$k - 1] += \intdiv($acc[$k], 10);
            $acc[$k] %= 10;
        }
        $out = '';
        foreach ($acc as $d) {
            $out .= (string) $d;
        }
        $out = \ltrim($out, '0');
        return $out === '' ? '0' : $out;
    }

    /** @return array{0:string,1:string} [quotient digits, remainder digits] */
    private static function divmodMag(string $num, string $den): array
    {
        $num = \ltrim($num, '0');
        if ($num === '') { $num = '0'; }
        $quotient = '';
        $rem = '0';
        $len = \strlen($num);
        for ($i = 0; $i < $len; $i++) {
            $rem = \ltrim($rem . $num[$i], '0');
            if ($rem === '') { $rem = '0'; }
            $digit = 0;
            while (self::cmpMag($rem, $den) >= 0) {
                $rem = self::subMag($rem, $den);
                $digit++;
            }
            $quotient .= (string) $digit;
        }
        $quotient = \ltrim($quotient, '0');
        if ($quotient === '') { $quotient = '0'; }
        return [$quotient, $rem === '' ? '0' : $rem];
    }
}
