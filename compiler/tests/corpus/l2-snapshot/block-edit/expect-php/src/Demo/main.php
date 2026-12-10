<?php
declare(strict_types=1);

namespace Demo;

// wpx: main.wpx decl 0
function __wpx_block_demo_card($__wpx_attributes, $__wpx_content = '', $__wpx_block = null): string
{
    if (!\is_array($__wpx_attributes)) { $__wpx_attributes = []; }
    if (!\is_string($__wpx_attributes['heading'] ?? null)) { $__wpx_attributes['heading'] = ''; }
    if (!\is_string($__wpx_attributes['url'] ?? null)) { $__wpx_attributes['url'] = ''; }
    $attributes = $__wpx_attributes;
    $__wpx_out0 = '';
    $__wpx_out0 .= '<div';
    $__wpx_out0 .= ' class="' . \esc_attr(('card' ?? '')) . '"';
    $__wpx_out0 .= '>';
    $__wpx_out0 .= '<h2';
    $__wpx_out0 .= '>';
    $__wpx_out0 .= \esc_html(($attributes['heading'] ?? ''));
    $__wpx_out0 .= '</h2>';
    $__wpx_out0 .= '<a';
    $__wpx_out0 .= ' href="' . \esc_attr(\esc_url(($attributes['url'] ?? ''))) . '"';
    $__wpx_out0 .= '>';
    $__wpx_out0 .= \esc_html(('Open' ?? ''));
    $__wpx_out0 .= '</a>';
    $__wpx_out0 .= '</div>';
    return $__wpx_out0;
    return "";
}

