<?php
declare(strict_types=1);

namespace Demo;

// wpx: main.wpx decl 0
function clean_text(string $x): string {
    return \esc_html($x);
}

// wpx: main.wpx decl 1
function clean_url(string $x): string {
    return \esc_url($x);
}

// wpx: main.wpx decl 2
function clean_post(string $x): string {
    return \wp_kses_post($x);
}

// wpx: main.wpx decl 3
function render_card(string $title, string $url): string {
    $safe_title = \esc_html($title);
    $__wpx_out0 = '';
    $__wpx_out0 .= '<div';
    $__wpx_out0 .= ' title="' . \esc_attr(($safe_title ?? '')) . '"';
    $__wpx_out0 .= '>';
    $__wpx_out0 .= \esc_html(($safe_title ?? ''));
    $__wpx_out0 .= '</div>';
    return $__wpx_out0;
}

