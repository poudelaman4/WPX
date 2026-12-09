<?php
/*
Plugin Name: Demo
Version: 0.1.0
Requires PHP: 8.3
Requires at least: 6.5
*/
declare(strict_types=1);

require_once __DIR__ . '/wpx/vendor/Result.php';
require_once __DIR__ . '/wpx/vendor/Decimal.php';
require_once __DIR__ . '/wpx/vendor/Util.php';
require_once __DIR__ . '/wpx/vendor/Query.php';
require_once __DIR__ . '/src/Demo/main.php';

function __wpx_demo_requirements_met(): bool
{
    return true;
}

function __wpx_demo_load_registrations(): void
{
    if (!__wpx_demo_requirements_met()) {
        \add_action('admin_notices', static function (): void {
            echo '<div class="notice notice-warning"><p>A required WPX plugin is missing.</p></div>';
        });
        return;
    }
    \add_action('rest_api_init', '__wpx_demo_register_rest');
    \add_action('init', '__wpx_demo_register_init', 9);
    \add_action('admin_menu', '__wpx_demo_register_admin', 9);
}

\add_action('plugins_loaded', '__wpx_demo_load_registrations');

function __wpx_demo_register_rest(): void
{
}

function __wpx_demo_register_init(): void
{
}

function __wpx_demo_register_admin(): void
{
}

\register_activation_hook(__FILE__, '__wpx_demo_activate');

function __wpx_demo_activate(): void
{
    if (\is_multisite()) {
        \wp_die('WPX v0.1 does not support multisite.');
    }
    __wpx_demo_dbdelta();
}

function __wpx_demo_dbdelta(): void
{
    global $wpdb;
    if (!\function_exists('dbDelta')) {
        require_once ABSPATH . 'wp-admin/includes/upgrade.php';
    }
    $sqlStudent = "CREATE TABLE IF NOT EXISTS {$wpdb->prefix}students (`id` bigint(20) unsigned NOT NULL AUTO_INCREMENT, `balance` decimal(20,6) NOT NULL, PRIMARY KEY (`id`)) " . $wpdb->get_charset_collate();
    dbDelta($sqlStudent);
    $sqlCourse = "CREATE TABLE IF NOT EXISTS {$wpdb->prefix}courses (`id` bigint(20) unsigned NOT NULL AUTO_INCREMENT, `fee` decimal(20,6) NOT NULL, PRIMARY KEY (`id`)) " . $wpdb->get_charset_collate();
    dbDelta($sqlCourse);
    $sqlEnrollment = "CREATE TABLE IF NOT EXISTS {$wpdb->prefix}enrollments (`id` bigint(20) unsigned NOT NULL AUTO_INCREMENT, `student` bigint(20) NOT NULL, `course` bigint(20) NOT NULL, PRIMARY KEY (`id`)) " . $wpdb->get_charset_collate();
    dbDelta($sqlEnrollment);
}
