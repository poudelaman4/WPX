<?php
declare(strict_types=1);

namespace Demo;

// wpx: main.wpx decl 0
function quantize(string $x): string {
    return \Demo\WPX\Decimal::round($x, 2);
}

// wpx: main.wpx decl 1
function __wpx_block_demo_price($__wpx_attributes, $__wpx_content = '', $__wpx_block = null): string
{
    if (!\is_array($__wpx_attributes)) { $__wpx_attributes = []; }
    if (!\is_string($__wpx_attributes['amount'] ?? null)) { return ""; }
    $attributes = $__wpx_attributes;
    $__wpx_out0 = '';
    $__wpx_out0 .= '<span';
    $__wpx_out0 .= '>';
    $__wpx_out0 .= '<quantize';
    $__wpx_out0 .= ' ="' . \esc_attr((string)($attributes['amount'] ?? '')) . '"';
    $__wpx_out0 .= '>';
    $__wpx_out0 .= '</quantize>';
    $__wpx_out0 .= '</span>';
    return $__wpx_out0;
    return "";
}

