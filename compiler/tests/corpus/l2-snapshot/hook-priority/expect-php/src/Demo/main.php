<?php
declare(strict_types=1);

namespace Demo;

// wpx: main.wpx decl 0
function __wpx_hook_init(...$__wpha_args): void
{
    try {
        \error_log('early');
    } catch (\Error $__wpx_e) {
        \error_log('WPX hook failed: ' . $__wpx_e->getMessage());
    }
}

// wpx: main.wpx decl 1
function __wpx_hook_save_post(...$__wpha_args): void
{
    try {
        $post_id = $__wpha_args[0] ?? null;
        if (!\is_int($post_id)) { throw new \TypeError('WPX boundary type mismatch'); }
        \error_log('saved');
    } catch (\Error $__wpx_e) {
        \error_log('WPX hook failed: ' . $__wpx_e->getMessage());
    }
}

// wpx: main.wpx decl 2
function __wpx_filter_the_title(...$__wpha_args): mixed
{
    try {
        $title = $__wpha_args[0] ?? null;
        if (!\is_string($title)) { throw new \TypeError('WPX boundary type mismatch'); }
        $post_id = $__wpha_args[1] ?? null;
        if (!\is_int($post_id)) { throw new \TypeError('WPX boundary type mismatch'); }
        return $title;
    } catch (\Error $__wpx_e) {
        \error_log('WPX filter failed: ' . $__wpx_e->getMessage());
        return $__wpha_args[0] ?? null;
    }
}

