<?php
declare(strict_types=1);

namespace Demo;

// wpx: main.wpx decl 0
function __wpx_block_demo_profile($__wpx_attributes, $__wpx_content = '', $__wpx_block = null): string
{
    if (!\is_array($__wpx_attributes)) { $__wpx_attributes = []; }
    if (!\is_string($__wpx_attributes['heading'] ?? null)) { $__wpx_attributes['heading'] = ''; }
    if (!\is_bool($__wpx_attributes['active'] ?? null)) { $__wpx_attributes['active'] = true; }
    $attributes = $__wpx_attributes;
    $__wpx_out0 = '';
    $__wpx_out0 .= '<div';
    $__wpx_out0 .= '>';
    $__wpx_out0 .= '<h2';
    $__wpx_out0 .= '>';
    $__wpx_out0 .= \esc_html(($attributes['heading'] ?? ''));
    $__wpx_out0 .= '</h2>';
    $__wpx_out0 .= '</div>';
    return $__wpx_out0;
    return "";
}

