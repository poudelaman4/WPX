<?php
declare(strict_types=1);

namespace Demo;

// wpx: main.wpx decl 0
function __wpx_ep_perm_0(): bool
{
    return \current_user_can('edit_posts');
}
function __wpx_ep_put_0(\WP_REST_Request $__wpx_request): mixed
{
    $__wpx_url = $__wpx_request->get_url_params();
    $id = (string) ($__wpx_url['id'] ?? '');
    // wpx: csrf check (side-effect-free verify)
    $__wpx_nonce = $__wpx_request->get_param('_wpnonce');
    if (!\is_string($__wpx_nonce)) { $__wpx_nonce = $__wpx_request->get_header('X-WP-Nonce'); }
    if (!\is_string($__wpx_nonce) || !\wp_verify_nonce($__wpx_nonce, 'demo_update_item')) { return new \WP_Error('csrf_failed', 'CSRF check failed.', ['status' => 403]); }
    $__wpx_raw0 = $__wpx_request->get_param('qty');
    $qty = $__wpx_raw0 === null ? 1 : (\filter_var($__wpx_raw0, \FILTER_VALIDATE_INT) === false ? null : (int) $__wpx_raw0);
    if ($qty === null) { return new \WP_Error('invalid_param', 'Invalid parameter.', ['status' => 400]); }
    $__wpx_raw1 = $__wpx_request->get_param('note');
    $note = $__wpx_raw1 === null ? null : (\is_scalar($__wpx_raw1) ? (string) $__wpx_raw1 : null);
    $__wpx_raw2 = $__wpx_request->get_param('at');
    $at = $__wpx_raw2 === null ? null : (function ($__wpx_v) { try { return (new \DateTimeImmutable((string) $__wpx_v))->setTimezone(new \DateTimeZone('UTC'))->format('Y-m-d H:i:s'); } catch (\Throwable $__wpx_e) { return null; } })($__wpx_raw2);
    $__wpx_c3 = $id;
    $item_id = (\filter_var($__wpx_c3, \FILTER_VALIDATE_INT) === false ? null : (int) $__wpx_c3);
    if (($item_id === null)) {
        $__wpx_br4 = \Demo\WPX\Result::failure('not_found', 'No such item.');
        return $__wpx_br4->is_ok() ? \Demo\WPX\Util::serialize($__wpx_br4->value()) : (function ($__wpx_r) { $__wpx_code = $__wpx_r->code() ?? 'error'; $__wpx_status = match ($__wpx_code) { 'validation_failed' => 400, 'not_found' => 404, 'db_error' => 500, 'transaction_failed' => 500, default => 400 }; return new \WP_Error($__wpx_code, $__wpx_r->message() ?? '', ['status' => $__wpx_status]); })($__wpx_br4);
    }
    return \Demo\WPX\Util::serialize(['id' => $item_id, 'qty' => $qty, 'note' => $note, 'at' => $at]);
    return null;
}

// wpx: main.wpx decl 1
function __wpx_ep_perm_1(): bool
{
    return \current_user_can('edit_posts');
}
function __wpx_ep_patch_1(\WP_REST_Request $__wpx_request): mixed
{
    $__wpx_url = $__wpx_request->get_url_params();
    $id = (string) ($__wpx_url['id'] ?? '');
    // wpx: csrf check (side-effect-free verify)
    $__wpx_nonce = $__wpx_request->get_param('_ajax_nonce');
    if (!\is_string($__wpx_nonce)) { $__wpx_nonce = $__wpx_request->get_param('_wpnonce'); }
    if (!\is_string($__wpx_nonce)) { $__wpx_nonce = $__wpx_request->get_header('X-WP-Nonce'); }
    if (!\is_string($__wpx_nonce) || !\wp_verify_nonce($__wpx_nonce, 'demo_patch_item')) { return new \WP_Error('csrf_failed', 'CSRF check failed.', ['status' => 403]); }
    $__wpx_raw0 = $__wpx_request->get_param('qty');
    $qty = $__wpx_raw0 === null ? null : (\filter_var($__wpx_raw0, \FILTER_VALIDATE_INT) === false ? null : (int) $__wpx_raw0);
    return \Demo\WPX\Util::serialize(['qty' => $qty]);
    return null;
}

// wpx: main.wpx decl 2
function __wpx_ep_perm_2(): bool
{
    return true;
}
function __wpx_ep_delete_2(\WP_REST_Request $__wpx_request): mixed
{
    $__wpx_url = $__wpx_request->get_url_params();
    $id = (string) ($__wpx_url['id'] ?? '');
    // wpx: csrf core (comment only)
    return \Demo\WPX\Util::serialize(['deleted' => $id]);
    return null;
}

// wpx: main.wpx decl 3
function __wpx_ep_perm_3(): bool
{
    return true;
}
function __wpx_ep_post_3(\WP_REST_Request $__wpx_request): mixed
{
    $__wpx_url = $__wpx_request->get_url_params();
    // wpx: csrf check (side-effect-free verify)
    $__wpx_nonce = $__wpx_request->get_param('_wpnonce');
    if (!\is_string($__wpx_nonce)) { $__wpx_nonce = $__wpx_request->get_header('X-WP-Nonce'); }
    if (!\is_string($__wpx_nonce) || !\wp_verify_nonce($__wpx_nonce, -1)) { return new \WP_Error('csrf_failed', 'CSRF check failed.', ['status' => 403]); }
    $__wpx_raw0 = $__wpx_request->get_param('qty');
    $qty = $__wpx_raw0 === null ? 1 : (\filter_var($__wpx_raw0, \FILTER_VALIDATE_INT) === false ? null : (int) $__wpx_raw0);
    if ($qty === null) { return new \WP_Error('invalid_param', 'Invalid parameter.', ['status' => 400]); }
    return \Demo\WPX\Util::serialize(['qty' => $qty]);
    return null;
}

