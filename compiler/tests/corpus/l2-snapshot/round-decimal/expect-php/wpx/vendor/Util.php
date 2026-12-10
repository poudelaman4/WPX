<?php
declare(strict_types=1);

namespace Demo\WPX;

final class Util
{
    public static function same(mixed $a, mixed $b): bool
    {
        if (\is_array($a) && \is_array($b)) {
            $aList = \array_is_list($a);
            $bList = \array_is_list($b);
            if ($aList !== $bList) {
                return false;
            }
            if ($aList) {
                if (\count($a) !== \count($b)) {
                    return false;
                }
                foreach ($a as $i => $v) {
                    if (!self::same($v, $b[$i])) {
                        return false;
                    }
                }
                return true;
            }
            $ka = \array_keys($a);
            $kb = \array_keys($b);
            \sort($ka);
            \sort($kb);
            if ($ka !== $kb) {
                return false;
            }
            foreach ($a as $k => $v) {
                if (!self::same($v, $b[$k])) {
                    return false;
                }
            }
            return true;
        }
        if (\is_string($a) && \is_string($b) && \is_numeric($a) && \is_numeric($b)) {
            return Decimal::eq($a, $b);
        }
        return $a === $b;
    }

    public static function contains(mixed $needle, array $haystack): bool
    {
        foreach ($haystack as $item) {
            if (self::same($needle, $item)) {
                return true;
            }
        }
        return false;
    }

    public static function slice(string $s, int $start, int $end): string
    {
        $len = \mb_strlen($s);
        $start = \max(0, \min($start, $len));
        $end = \max(0, \min($end, $len));
        if ($end <= $start) {
            return '';
        }
        return \mb_substr($s, $start, $end - $start);
    }

    public static function uuid(): string
    {
        $b = \random_bytes(16);
        $b[6] = \chr((\ord($b[6]) & 0x0f) | 0x40);
        $b[8] = \chr((\ord($b[8]) & 0x3f) | 0x80);
        return \vsprintf('%s%s-%s-%s-%s-%s%s%s', \str_split(\bin2hex($b), 4));
    }

    public static function serialize(mixed $value): mixed
    {
        if (\is_object($value) && \method_exists($value, 'toArray')) {
            $out = [];
            foreach ($value->toArray() as $k => $v) {
                $out[$k] = self::serialize($v);
            }
            return $out;
        }
        if (\is_array($value)) {
            $out = [];
            foreach ($value as $k => $v) {
                $out[$k] = self::serialize($v);
            }
            return $out;
        }
        return $value;
    }
}
