<?php
declare(strict_types=1);

namespace Demo;

// wpx: main.wpx decl 0
function __wpx_component_labeled_span(string $text): string {
    $__wpx_out0 = '';
    $__wpx_out0 .= '<span';
    $__wpx_out0 .= ' class="' . \esc_attr(('lbl' ?? '')) . '"';
    $__wpx_out0 .= '>';
    $__wpx_out0 .= \esc_html(($text ?? ''));
    $__wpx_out0 .= '</span>';
    return $__wpx_out0;
}

// wpx: main.wpx decl 1
function __wpx_block_demo_x($__wpx_attributes, $__wpx_content = '', $__wpx_block = null): string
{
    if (!\is_array($__wpx_attributes)) { $__wpx_attributes = []; }
    if (!\is_string($__wpx_attributes['heading'] ?? null)) { $__wpx_attributes['heading'] = ''; }
    $attributes = $__wpx_attributes;
    $__wpx_out0 = '';
    $__wpx_out0 .= '<div';
    $__wpx_out0 .= '>';
    $__wpx_out0 .= __wpx_component_labeled_span($attributes['heading']);
    $__wpx_out0 .= '</div>';
    return $__wpx_out0;
    return "";
}

