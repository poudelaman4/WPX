<?php
declare(strict_types=1);

namespace Demo;

// wpx: main.wpx decl 0
function __wpx_admin_bare(): void
{
    if (!\current_user_can('manage_options')) { \wp_die('Forbidden', 403); }
    $__wpx_out0 = '';
    $__wpx_out0 .= '<p';
    $__wpx_out0 .= '>';
    $__wpx_out0 .= \esc_html(('Bare page' ?? ''));
    $__wpx_out0 .= '</p>';
    echo $__wpx_out0;
}

// wpx: main.wpx decl 1
function __wpx_admin_titled(): void
{
    if (!\current_user_can('edit_posts')) { \wp_die('Forbidden', 403); }
}

