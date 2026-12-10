<?php
declare(strict_types=1);

namespace Demo\WPX;

final class Result
{
    private function __construct(
        private bool $ok,
        private mixed $value,
        private ?\WP_Error $error,
    ) {
    }

    public static function success(mixed $value = null): self
    {
        return new self(true, $value, null);
    }

    public static function failure(string $code, string $message): self
    {
        return new self(false, null, new \WP_Error($code, $message));
    }

    public function is_ok(): bool
    {
        return $this->ok;
    }

    public function value(): mixed
    {
        return $this->value;
    }

    public function error(): ?\WP_Error
    {
        return $this->error;
    }

    public function code(): ?string
    {
        return $this->error?->get_error_code();
    }

    public function message(): ?string
    {
        return $this->error?->get_error_message();
    }
}
