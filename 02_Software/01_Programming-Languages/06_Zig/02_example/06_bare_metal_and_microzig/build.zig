const std = @import("std");

pub fn build(b: *std.Build) void {
    const chip = b.resolveTargetQuery(.{
        .cpu_arch = .thumb,
        .cpu_model = .{ .explicit = &std.Target.arm.cpu.cortex_m4 },
        .os_tag = .freestanding,
        .abi = .eabi,
    });

    const firmware = b.addExecutable(.{
        .name = "blinky.elf",
        .root_module = b.createModule(.{
            .root_source_file = b.path("src/main.zig"),
            .target = chip,
            .optimize = .small,
            .single_threaded = true,
        }),
    });
    firmware.entry = .{ .symbol_name = "resetHandler" };
    firmware.setLinkerScript(b.path("link.ld"));
    b.installArtifact(firmware);

    // The register layouts do not need the chip: test them on the PC.
    const tests = b.addTest(.{
        .root_module = b.createModule(.{
            .root_source_file = b.path("src/registers.zig"),
            .target = b.graph.host,
        }),
    });
    const run_tests = b.addRunArtifact(tests);
    const test_step = b.step("test", "Test the register layouts on the PC");
    test_step.dependOn(&run_tests.step);
}
