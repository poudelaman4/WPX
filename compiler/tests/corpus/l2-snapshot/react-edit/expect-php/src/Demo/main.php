<?php
declare(strict_types=1);

namespace Demo;

// wpx: main.wpx decl 0
function label_for(string $label): string {
    $upper = $label;
    $i = 0;
    while (($i < 2)) {
        $upper = ($upper . '!');
        $i = ($i + 1);
    }
    return $upper;
}

// wpx: main.wpx decl 1
function __wpx_block_demo_counter($__wpx_attributes, $__wpx_content = '', $__wpx_block = null): string
{
    if (!\is_array($__wpx_attributes)) { $__wpx_attributes = []; }
    if (!\is_string($__wpx_attributes['label'] ?? null)) { $__wpx_attributes['label'] = 'Count'; }
    $attributes = $__wpx_attributes;
    $__wpx_out0 = '';
    $__wpx_out0 .= '<span';
    $__wpx_out0 .= '>';
    $__wpx_out0 .= \esc_html(($attributes['label'] ?? ''));
    $__wpx_out0 .= '</span>';
    return $__wpx_out0;
    return "";
}

