//! Each instruction group, run as small hand-written programs on a zone of a few points.

use super::{Program, Vm};
use crate::Error;
use crate::font::Limits;
use crate::math::UNIT;
use crate::zone::{TOUCHED_X, TOUCHED_Y, Zone};

/// The limits of the test interpreter.
const LIMITS: Limits = Limits {
    twilight_points: 4,
    storage: 4,
    function_defs: 4,
    stack: 32,
};

/// 1/sqrt(2) in 2.14.
const DIAGONAL: i32 = 0x2D41;

/// `PUSHW` of 1 to 8 `values`, each within 16 bits.
fn push(values: &[i32]) -> Vec<u8> {
    let count = u8::try_from(values.len()).expect("at most 8 values");
    let mut code = vec![0xB7 + count];
    for &value in values {
        code.extend(i16::try_from(value).expect("a 16-bit value").to_be_bytes());
    }
    code
}

/// `values` pushed, then `ops`.
fn program(values: &[i32], ops: &[u8]) -> Vec<u8> {
    [push(values), ops.to_vec()].concat()
}

/// An interpreter at 10 pixels per em of 1000 units, with the control values 64, 100, 0 and
/// -32, and a glyph zone of `points` in one contour.
fn vm_with(points: &[(i32, i32)]) -> Vm {
    let mut vm = Vm::new(LIMITS, 10, 1000);
    vm.cvt = vec![64, 100, 0, -32];
    vm.zones[1] = Zone {
        original: points.to_vec(),
        current: points.to_vec(),
        touched: vec![0; points.len()],
        on_curve: vec![true; points.len()],
        ends: points.len().checked_sub(1).into_iter().collect(),
    };
    vm
}

/// Runs `code` as a glyph program of `vm` and gives the stack it leaves.
fn run(vm: &mut Vm, code: &[u8]) -> Result<Vec<i32>, Error> {
    vm.run_program(Program::Glyph, code)?;
    Ok(vm.stack.clone())
}

/// The stack that `code` leaves as a glyph program on an empty zone.
fn stack(code: &[u8]) -> Result<Vec<i32>, Error> {
    run(&mut vm_with(&[]), code)
}

/// The current points of the glyph zone after `code` runs on `points`.
fn moved(points: &[(i32, i32)], code: &[u8]) -> Vec<(i32, i32)> {
    let mut vm = vm_with(points);
    run(&mut vm, code).expect("the program runs");
    vm.zones[1].current.clone()
}

/// A program and the stack or error it gives.
type Case = (Vec<u8>, Result<Vec<i32>, Error>);

/// Checks each case as a glyph program of `vm`, one after the other.
fn check_runs(vm: &mut Vm, cases: &[Case]) {
    for (k, (code, expected)) in cases.iter().enumerate() {
        assert_eq!(&run(vm, code), expected, "case {k}");
    }
}

/// Checks each case as a glyph program on an empty zone.
fn check_stacks(cases: &[Case]) {
    for (k, (code, expected)) in cases.iter().enumerate() {
        assert_eq!(&stack(code), expected, "case {k}");
    }
}

/// Checks where point 1 of a zone of points 0 and 1 goes: the x of point 1, the program and
/// the place it should take.
fn check_second_point(cases: &[(i32, Vec<u8>, (i32, i32))]) {
    for (k, (x, code, expected)) in cases.iter().enumerate() {
        assert_eq!(moved(&[(0, 0), (*x, 0)], code)[1], *expected, "case {k}");
    }
}

#[test]
fn pushes_bytes_and_words() {
    let code = [
        0x40, 2, 1, 255, 0x41, 1, 0xFF, 0xFE, 0xB1, 7, 8, 0xB8, 0x01, 0x2C,
    ];
    assert_eq!(stack(&code), Ok(vec![1, 255, -2, 7, 8, 300]));
    assert_eq!(stack(&[0xB1, 7]), Err(Error::Flow));
    assert_eq!(stack(&[0x40]), Err(Error::Flow));
    let mut many = vec![0x40, 255];
    many.extend([0; 255]);
    let twice = [many.clone(), many].concat();
    assert_eq!(stack(&twice), Err(Error::Stack));
}

#[test]
fn manages_the_stack() {
    check_stacks(&[
        (program(&[1, 2], &[0x20]), Ok(vec![1, 2, 2])),
        (program(&[1, 2], &[0x21]), Ok(vec![1])),
        (program(&[1, 2], &[0x22]), Ok(vec![])),
        (program(&[1, 2], &[0x23]), Ok(vec![2, 1])),
        (program(&[1, 2], &[0x24]), Ok(vec![1, 2, 2])),
        (program(&[7, 8, 9, 3], &[0x25]), Ok(vec![7, 8, 9, 7])),
        (program(&[7, 8, 9, 3], &[0x26]), Ok(vec![8, 9, 7])),
        (program(&[1, 2, 3], &[0x8A]), Ok(vec![2, 3, 1])),
        (vec![0x21], Err(Error::Stack)),
        (vec![0x20], Err(Error::Stack)),
        (program(&[5, 0], &[0x25]), Err(Error::Stack)),
        (program(&[5, 2], &[0x26]), Err(Error::Stack)),
        (program(&[-1], &[0x25]), Err(Error::Range)),
    ]);
}

#[test]
fn computes_in_26_6() {
    let cases: [(&[i32], u8, i32); 10] = [
        (&[3, 5], 0x60, 8),
        (&[3, 5], 0x61, -2),
        (&[128, 64], 0x62, 128),
        (&[96, 128], 0x63, 192),
        (&[-5], 0x64, 5),
        (&[5], 0x65, -5),
        (&[100], 0x66, 64),
        (&[100], 0x67, 128),
        (&[3, 5], 0x8B, 5),
        (&[3, 5], 0x8C, 3),
    ];
    for (values, op, expected) in cases {
        assert_eq!(
            stack(&program(values, &[op])),
            Ok(vec![expected]),
            "{op:#04x}"
        );
    }
    assert_eq!(stack(&program(&[1, 0], &[0x62])), Err(Error::Arithmetic));
}

#[test]
fn compares_and_combines() {
    let cases = [
        (0x50, 1),
        (0x51, 1),
        (0x52, 0),
        (0x53, 0),
        (0x54, 0),
        (0x55, 1),
    ];
    for (op, expected) in cases {
        assert_eq!(
            stack(&program(&[3, 5], &[op])),
            Ok(vec![expected]),
            "{op:#04x}"
        );
    }
    assert_eq!(stack(&program(&[1, 0], &[0x5A])), Ok(vec![0]));
    assert_eq!(stack(&program(&[1, 0], &[0x5B])), Ok(vec![1]));
    assert_eq!(stack(&program(&[0], &[0x5C])), Ok(vec![1]));
    // ODD and EVEN round first: 1.5 pixels rounds to 2.
    assert_eq!(stack(&program(&[96], &[0x56])), Ok(vec![0]));
    assert_eq!(stack(&program(&[96], &[0x57])), Ok(vec![1]));
}

#[test]
fn rounds_by_the_round_state() {
    // 100 is 1.5625 pixels: RTG, RTHG, RTDG, RDTG, RUTG and ROFF.
    let states = [
        (0x18, 128),
        (0x19, 96),
        (0x3D, 96),
        (0x7D, 64),
        (0x7C, 128),
        (0x7A, 100),
    ];
    let mut cases: Vec<Case> = states
        .iter()
        .map(|&(state, expected)| (program(&[100], &[state, 0x68]), Ok(vec![expected])))
        .collect();
    cases.extend([
        (program(&[-100], &[0x68]), Ok(vec![-128])),
        (program(&[100], &[0x6C]), Ok(vec![100])),
        // SROUND: a period of half a pixel, a phase of a quarter period, the largest
        // threshold.
        (program(&[100, 0x10], &[0x76, 0x68]), Ok(vec![104])),
        // A distance that would round below zero takes the phase.
        (program(&[0, 0x34], &[0x76, 0x68]), Ok(vec![24])),
        // S45ROUND: a period of the grid times 1/sqrt(2), the threshold of RTG.
        (program(&[100, 0x48], &[0x77, 0x68]), Ok(vec![90])),
        // A period of two pixels and a phase of three quarters.
        (program(&[64, 0xB8], &[0x76, 0x68]), Ok(vec![96])),
    ]);
    check_stacks(&cases);
}

#[test]
fn branches_on_if_and_else() {
    let branch = |condition| program(&[condition], &[0x58, 0xB0, 10, 0x1B, 0xB0, 20, 0x59]);
    assert_eq!(stack(&branch(1)), Ok(vec![10]));
    assert_eq!(stack(&branch(0)), Ok(vec![20]));
    // A skipped branch steps over pushed bytes and nested IFs.
    let nested = program(&[0], &[0x58, 0xB0, 0x58, 0x58, 0x59, 0x1B, 0xB0, 30, 0x59]);
    assert_eq!(stack(&nested), Ok(vec![30]));
    let without_else = program(&[0], &[0x58, 0xB0, 1, 0x59, 0xB0, 2]);
    assert_eq!(stack(&without_else), Ok(vec![2]));
    assert_eq!(stack(&program(&[0], &[0x58, 0xB0, 1])), Err(Error::Flow));
}

#[test]
fn jumps_relative_to_the_jump() {
    let conditional = |op, flag| program(&[3, flag], &[op, 0xB0, 1, 0xB0, 2]);
    check_stacks(&[
        (program(&[3], &[0x1C, 0xB0, 1, 0xB0, 2]), Ok(vec![2])),
        (conditional(0x78, 1), Ok(vec![2])),
        (conditional(0x78, 0), Ok(vec![1, 2])),
        (conditional(0x79, 0), Ok(vec![2])),
        (conditional(0x79, 1), Ok(vec![1, 2])),
        (program(&[50], &[0x1C]), Err(Error::Flow)),
        (program(&[0], &[0x1C]), Err(Error::Flow)),
        (program(&[-9], &[0x1C]), Err(Error::Flow)),
        // A loop without end runs out of its instruction budget.
        (program(&[-3], &[0x1C]), Err(Error::Limit)),
    ]);
}

#[test]
fn defines_and_calls_functions() {
    let define = program(&[1], &[0x2C, 0xB0, 7, 0x2D]);
    let then = |code: Vec<u8>| [define.clone(), code].concat();
    let recursive = [
        program(&[1], &[0x2C, 0xB0, 1, 0x2B, 0x2D]),
        program(&[1], &[0x2B]),
    ]
    .concat();
    check_stacks(&[
        (then(program(&[1], &[0x2B])), Ok(vec![7])),
        (then(program(&[3, 1], &[0x2A])), Ok(vec![7, 7, 7])),
        (then(program(&[0, 1], &[0x2A])), Ok(vec![])),
        (program(&[2], &[0x2B]), Err(Error::Range)),
        (program(&[9], &[0x2C, 0x2D]), Err(Error::Range)),
        (program(&[1], &[0x2C, 0xB0, 7]), Err(Error::Flow)),
        (program(&[1], &[0x2C, 0x2C, 0x2D]), Err(Error::Flow)),
        (recursive, Err(Error::Limit)),
    ]);
}

#[test]
fn charges_each_call_of_a_loop_call_to_the_budget() {
    // A function without instructions, called 32,767 * 32,767 / 64 = 16,775,168 times: more
    // calls than the budget has instructions.
    let empty = program(&[2], &[0x2C, 0x2D]);
    let many = program(&[32_767, 32_767], &[0x63]);
    let calls = |count: Vec<u8>| [empty.clone(), count, program(&[2], &[0x2A])].concat();
    check_stacks(&[
        (calls(program(&[1_000], &[])), Ok(vec![])),
        (calls(many), Err(Error::Limit)),
    ]);
}

#[test]
fn defines_instructions_outside_glyph_programs() {
    let mut vm = vm_with(&[]);
    let definition = program(&[0x93], &[0x89, 0xB0, 5, 0x2D]);
    vm.run_program(Program::Font, &definition)
        .expect("the font program runs");
    assert_eq!(run(&mut vm, &[0x93]), Ok(vec![5]));
    assert_eq!(run(&mut vm, &[0x92]), Err(Error::Opcode(0x92)));
    let in_glyph = program(&[0x92], &[0x89, 0x2D]);
    assert_eq!(run(&mut vm, &in_glyph), Err(Error::Opcode(0x89)));
}

#[test]
fn reads_and_writes_storage_and_control_values() {
    let mut vm = vm_with(&[]);
    assert_eq!(
        run(&mut vm, &program(&[2, 2, 99], &[0x42, 0x43])),
        Ok(vec![99])
    );
    assert_eq!(
        run(&mut vm, &program(&[1, 1, 70], &[0x44, 0x45])),
        Ok(vec![70])
    );
    // WCVTF takes font units: 100 units at 10 pixels per em of 1000 are one pixel.
    assert_eq!(
        run(&mut vm, &program(&[1, 1, 100], &[0x70, 0x45])),
        Ok(vec![64])
    );
    assert_eq!(run(&mut vm, &program(&[9], &[0x43])), Err(Error::Range));
    assert_eq!(run(&mut vm, &program(&[9], &[0x45])), Err(Error::Range));
    assert_eq!(run(&mut vm, &program(&[9, 1], &[0x42])), Err(Error::Range));
    assert_eq!(run(&mut vm, &program(&[9, 1], &[0x44])), Err(Error::Range));
}

#[test]
fn sets_the_vectors() {
    let mut vm = vm_with(&[(0, 0), (64, 64)]);
    check_runs(
        &mut vm,
        &[
            (vec![0x00, 0x0C, 0x0D], Ok(vec![0, UNIT, 0, UNIT])),
            (vec![0x03, 0x04, 0x0C, 0x0D], Ok(vec![UNIT, 0, 0, UNIT])),
            (vec![0x03, 0x04, 0x0E, 0x0D], Ok(vec![UNIT, 0])),
            (
                program(&[0x4000, 0x4000], &[0x0A, 0x0C]),
                Ok(vec![DIAGONAL, DIAGONAL]),
            ),
            (program(&[0, -5], &[0x0B, 0x0D]), Ok(vec![0, -UNIT])),
            (program(&[0, 0], &[0x0B]), Err(Error::Arithmetic)),
            (
                program(&[1, 0], &[0x06, 0x0C]),
                Ok(vec![DIAGONAL, DIAGONAL]),
            ),
            (
                program(&[1, 0], &[0x07, 0x0C]),
                Ok(vec![-DIAGONAL, DIAGONAL]),
            ),
            (
                program(&[1, 0], &[0x08, 0x0D]),
                Ok(vec![DIAGONAL, DIAGONAL]),
            ),
            (program(&[0, 0], &[0x09, 0x0D]), Ok(vec![UNIT, 0])),
        ],
    );
    // SDPVTL takes the dual vector from the original points.
    vm.zones[1].current[1] = (128, 0);
    run(&mut vm, &program(&[1, 0], &[0x86])).expect("SDPVTL runs");
    assert_eq!(
        (vm.gs.projection, vm.gs.dual),
        ((UNIT, 0), (DIAGONAL, DIAGONAL))
    );
}

#[test]
fn moves_a_point_to_an_intersection() {
    let crossing = [(0, 0), (128, 128), (0, 128), (128, 0), (5, 5)];
    let code = program(&[4, 0, 1, 2, 3], &[0x0F]);
    let mut vm = vm_with(&crossing);
    run(&mut vm, &code).expect("ISECT runs");
    assert_eq!(vm.zones[1].current[4], (64, 64));
    assert_eq!(vm.zones[1].touched[4], TOUCHED_X | TOUCHED_Y);
    let parallel = [(0, 0), (128, 0), (0, 64), (128, 64), (5, 5)];
    assert_eq!(moved(&parallel, &code)[4], (64, 32));
}

#[test]
fn sets_reference_points_and_zone_pointers() {
    let mut vm = vm_with(&[]);
    let code = program(&[1, 2, 3, 0, 1, 0], &[0x15, 0x14, 0x13, 0x10, 0x11, 0x12]);
    run(&mut vm, &code).expect("SZP and SRP run");
    assert_eq!((vm.gs.rp, vm.gs.zp), ([3, 2, 1], [0, 1, 0]));
    check_runs(
        &mut vm,
        &[
            (program(&[1], &[0x16]), Ok(vec![])),
            (program(&[2], &[0x16]), Err(Error::Range)),
            (program(&[-1], &[0x10]), Err(Error::Range)),
        ],
    );
    assert_eq!(vm.gs.zp, [1, 1, 1]);
}

#[test]
fn sets_distances_and_deltas() {
    let mut vm = vm_with(&[]);
    let setters = program(
        &[2, 4, 100, 16, 70, 32, 5],
        &[0x17, 0x1A, 0x1D, 0x1E, 0x1F, 0x5E, 0x5F],
    );
    run(&mut vm, &setters).expect("the setters run");
    let gs = vm.gs;
    let values = (
        gs.loop_count,
        gs.min_distance,
        gs.cut_in,
        gs.single_width_cut_in,
    );
    assert_eq!(values, (5, 32, 70, 16));
    assert_eq!((gs.single_width, gs.delta_base, gs.delta_shift), (64, 4, 2));
}

#[test]
fn sets_auto_flip_and_pops_scan_arguments() {
    let mut vm = vm_with(&[]);
    run(&mut vm, &[0x4E]).expect("FLIPOFF runs");
    assert!(!vm.gs.auto_flip);
    // SANGW, SCANCTRL, SCANTYPE and AA pop their argument and change nothing here.
    let pops = [0x7E, 0x85, 0x8D, 0x7F].map(|op| (program(&[1], &[op]), Ok(vec![])));
    check_runs(&mut vm, &pops);
    run(&mut vm, &[0x4D]).expect("FLIPON runs");
    assert!(vm.gs.auto_flip);
}

#[test]
fn sets_instruction_control() {
    let mut vm = vm_with(&[]);
    vm.run_program(Program::ControlValue, &program(&[1, 1], &[0x8E]))
        .expect("INSTCTRL runs");
    assert_eq!(vm.gs.instruct_control, 1);
    vm.run_program(
        Program::ControlValue,
        &program(&[0, 1, 2, 2], &[0x8E, 0x8E]),
    )
    .expect("INSTCTRL runs");
    assert_eq!(vm.gs.instruct_control, 2);
    // A glyph program may set only selector 3; other selectors change nothing.
    run(&mut vm, &program(&[0, 2], &[0x8E])).expect("INSTCTRL runs");
    assert_eq!(vm.gs.instruct_control, 2);
    run(&mut vm, &program(&[4, 3], &[0x8E])).expect("INSTCTRL runs");
    assert_eq!(vm.gs.instruct_control, 6);
    run(&mut vm, &program(&[7, 7], &[0x8E])).expect("INSTCTRL runs");
    assert_eq!(vm.gs.instruct_control, 6);
}

#[test]
fn answers_get_info_as_a_bi_level_rasterizer() {
    assert_eq!(stack(&program(&[1], &[0x88])), Ok(vec![35]));
    assert_eq!(stack(&program(&[0x3FFE], &[0x88])), Ok(vec![0]));
    assert_eq!(stack(&program(&[0x3FFF], &[0x88])), Ok(vec![35]));
}

#[test]
fn measures_points_and_sizes() {
    let mut vm = vm_with(&[(10, 20), (74, 84)]);
    vm.zones[1].current[1] = (100, 84);
    check_runs(
        &mut vm,
        &[
            (program(&[1, 1], &[0x46, 0x23, 0x47]), Ok(vec![100, 74])),
            // `MD` measures from the point popped first to the second one.
            (program(&[1, 0], &[0x49]), Ok(vec![90])),
            (program(&[1, 0], &[0x4A]), Ok(vec![64])),
            (program(&[0, 1], &[0x49]), Ok(vec![-90])),
            (vec![0x4B, 0x4C], Ok(vec![10, 640])),
        ],
    );
}

#[test]
fn sets_coordinates_from_the_stack() {
    let mut vm = vm_with(&[(10, 20), (74, 84)]);
    run(&mut vm, &program(&[0, 128], &[0x48])).expect("SCFS runs");
    assert_eq!(vm.zones[1].current[0], (128, 20));
    assert_eq!(vm.zones[1].touched[0], TOUCHED_X);
    // In the twilight zone SCFS moves the original point too.
    run(&mut vm, &program(&[0, 96, 0], &[0x15, 0x48])).expect("SCFS runs");
    assert_eq!(
        (vm.zones[0].current[0], vm.zones[0].original[0]),
        ((96, 0), (96, 0))
    );
    assert_eq!(run(&mut vm, &program(&[9], &[0x46])), Err(Error::Range));
}

#[test]
fn moves_direct_absolute() {
    let mut vm = vm_with(&[(100, 0), (10, 0)]);
    run(&mut vm, &program(&[0], &[0x2F])).expect("MDAP runs");
    assert_eq!(vm.zones[1].current[0], (128, 0));
    assert_eq!((vm.gs.rp[0], vm.gs.rp[1]), (0, 0));
    run(&mut vm, &program(&[1], &[0x2E])).expect("MDAP runs");
    assert_eq!(vm.zones[1].current[1], (10, 0));
    assert_eq!(vm.zones[1].touched, vec![TOUCHED_X, TOUCHED_X]);
    // A freedom vector across the projection vector moves nothing.
    let code = program(&[0], &[0x02, 0x05, 0x2F]);
    assert_eq!(moved(&[(100, 0)], &code), vec![(100, 0)]);
}

#[test]
fn moves_indirect_absolute_with_the_cut_in() {
    // The control value 100 is within the cut-in of 90, and rounds.
    assert_eq!(
        moved(&[(90, 0)], &program(&[0, 1], &[0x3F])),
        vec![(128, 0)]
    );
    // Farther than the cut-in, the point's own place rounds.
    assert_eq!(
        moved(&[(200, 0)], &program(&[0, 1], &[0x3F])),
        vec![(192, 0)]
    );
    // Without rounding the point takes the control value.
    assert_eq!(
        moved(&[(200, 0)], &program(&[0, 1], &[0x3E])),
        vec![(100, 0)]
    );
    // A twilight point first goes to the control value along the freedom vector.
    let mut vm = vm_with(&[]);
    run(&mut vm, &program(&[1, 1, 0], &[0x13, 0x3E])).expect("MIAP runs");
    assert_eq!(
        (vm.zones[0].current[1], vm.zones[0].original[1]),
        ((100, 0), (100, 0))
    );
    let mut vm = vm_with(&[(0, 0)]);
    assert_eq!(run(&mut vm, &program(&[0, 9], &[0x3E])), Err(Error::Range));
}

#[test]
fn moves_direct_relative() {
    // MDRP[rp0, min, round]: an original distance of 100 rounds to 128.
    let mut vm = vm_with(&[(0, 0), (100, 0)]);
    vm.zones[1].current[1] = (130, 0);
    run(&mut vm, &program(&[1], &[0xDC])).expect("MDRP runs");
    assert_eq!(vm.zones[1].current[1], (128, 0));
    assert_eq!(vm.gs.rp, [1, 0, 1]);
    // The minimum distance, on the side of the original distance.
    assert_eq!(
        moved(&[(0, 0), (10, 0)], &program(&[1], &[0xC8]))[1],
        (64, 0)
    );
    assert_eq!(
        moved(&[(0, 0), (-10, 0)], &program(&[1], &[0xC8]))[1],
        (-64, 0)
    );
    // A distance within the single width cut-in becomes the single width.
    let single = program(&[1, 100, 16], &[0x1E, 0x1F, 0xC0]);
    assert_eq!(moved(&[(0, 0), (70, 0)], &single)[1], (64, 0));
    let negative = program(&[1, 100, 16], &[0x1E, 0x1F, 0xC0]);
    assert_eq!(moved(&[(0, 0), (-70, 0)], &negative)[1], (-64, 0));
}

#[test]
fn moves_indirect_relative() {
    check_second_point(&[
        // MIRP[round]: the control value 100 is within the cut-in of 90, and rounds.
        (90, program(&[1, 1], &[0xE4]), (128, 0)),
        // Farther than the cut-in, the original distance rounds.
        (300, program(&[1, 1], &[0xE4]), (320, 0)),
        // Unrounded, the control value holds whatever the cut-in.
        (300, program(&[1, 1], &[0xE0]), (100, 0)),
        // Auto flip turns the control value to the side of the original distance.
        (-90, program(&[1, 1], &[0xE0]), (-100, 0)),
        (-90, program(&[1, 1], &[0x4E, 0xE0]), (100, 0)),
        // The minimum distance with a control value of zero.
        (10, program(&[1, 2], &[0xE8]), (64, 0)),
    ]);
}

#[test]
fn places_twilight_points_of_relative_moves() {
    // A twilight point first goes to the control value's distance from rp0.
    let mut vm = vm_with(&[(0, 0)]);
    run(&mut vm, &program(&[1, 1, 0], &[0x14, 0xF0])).expect("MIRP runs");
    assert_eq!(vm.zones[0].current[1], (100, 0));
    assert_eq!(vm.gs.rp, [1, 0, 1]);
}

#[test]
fn moves_stack_indirect_relative() {
    let mut vm = vm_with(&[(0, 0), (90, 0)]);
    run(&mut vm, &program(&[1, 40], &[0x3B])).expect("MSIRP runs");
    assert_eq!(vm.zones[1].current[1], (40, 0));
    assert_eq!(vm.gs.rp, [1, 0, 1]);
    let mut vm = vm_with(&[(0, 0)]);
    run(&mut vm, &program(&[2, 50, 0], &[0x14, 0x3A])).expect("MSIRP runs");
    assert_eq!(vm.zones[0].current[2], (50, 0));
    assert_eq!(vm.gs.rp, [0, 0, 2]);
}

#[test]
fn aligns_points() {
    let mut vm = vm_with(&[(30, 5), (100, 7), (200, 9)]);
    run(&mut vm, &program(&[1, 2, 2], &[0x17, 0x3C])).expect("ALIGNRP runs");
    assert_eq!(vm.zones[1].current, vec![(30, 5), (30, 7), (30, 9)]);
    assert_eq!(vm.gs.loop_count, 1);
    let halfway = moved(&[(0, 0), (100, 0)], &program(&[0, 1], &[0x27]));
    assert_eq!(halfway, vec![(50, 0), (50, 0)]);
    // A loop of zero moves no point.
    let none = moved(&[(0, 0), (100, 0)], &program(&[0], &[0x17, 0x3C]));
    assert_eq!(none, vec![(0, 0), (100, 0)]);
}

#[test]
fn untouches_points() {
    let mut vm = vm_with(&[(0, 0)]);
    vm.zones[1].touched[0] = TOUCHED_X | TOUCHED_Y;
    run(&mut vm, &program(&[0], &[0x29])).expect("UTP runs");
    assert_eq!(vm.zones[1].touched[0], TOUCHED_Y);
    run(&mut vm, &program(&[0], &[0x00, 0x29])).expect("UTP runs");
    assert_eq!(vm.zones[1].touched[0], 0);
}

#[test]
fn shifts_points_by_the_reference_move() {
    let mut vm = vm_with(&[(0, 0), (50, 0), (60, 0)]);
    vm.zones[1].current[0] = (10, 0);
    run(&mut vm, &program(&[1], &[0x32])).expect("SHP runs");
    assert_eq!(vm.zones[1].current, vec![(10, 0), (60, 0), (60, 0)]);
    let mut vm = vm_with(&[(0, 0), (50, 0), (60, 0)]);
    vm.zones[1].current[0] = (10, 0);
    run(&mut vm, &program(&[0], &[0x35])).expect("SHC runs");
    assert_eq!(vm.zones[1].current, vec![(10, 0), (60, 0), (70, 0)]);
    // SHZ leaves the reference point and the four phantom points.
    let mut zone = vec![(0, 0), (50, 0), (60, 0)];
    zone.extend([(0, 0); 4]);
    let mut vm = vm_with(&zone);
    vm.zones[1].current[0] = (10, 0);
    run(&mut vm, &program(&[1], &[0x36])).expect("SHZ runs");
    assert_eq!(
        vm.zones[1].current[..4],
        [(10, 0), (60, 0), (70, 0), (0, 0)]
    );
    run(&mut vm, &program(&[0], &[0x36])).expect("SHZ runs");
    assert_eq!(vm.zones[0].current, vec![(10, 0); 4]);
    assert_eq!(run(&mut vm, &program(&[2], &[0x36])), Err(Error::Range));
}

#[test]
fn shifts_points_by_pixels() {
    let code = program(&[1, 32], &[0x38]);
    assert_eq!(moved(&[(0, 0), (5, 5)], &code), vec![(0, 0), (37, 5)]);
    let mut vm = vm_with(&[(0, 0)]);
    run(&mut vm, &program(&[0, -64], &[0x01, 0x38])).expect("SHPIX runs");
    assert_eq!(vm.zones[1].current[0], (-64, 0));
    assert_eq!(vm.zones[1].touched[0], TOUCHED_X);
}

#[test]
fn interpolates_between_rp1_and_rp2() {
    let code = program(&[1, 0, 2], &[0x12, 0x11, 0x39]);
    let mut vm = vm_with(&[(0, 0), (25, 0), (100, 0)]);
    vm.zones[1].current[2] = (200, 0);
    run(&mut vm, &code).expect("IP runs");
    assert_eq!(vm.zones[1].current[1], (50, 0));
    // With rp1 and rp2 at one original place, a point keeps its original distance.
    let mut vm = vm_with(&[(0, 0), (25, 0), (0, 0)]);
    vm.zones[1].current[2] = (40, 0);
    run(&mut vm, &code).expect("IP runs");
    assert_eq!(vm.zones[1].current[1], (25, 0));
}

#[test]
fn flips_points_on_and_off_the_curve() {
    let mut vm = vm_with(&[(0, 0), (1, 1), (2, 2)]);
    run(&mut vm, &program(&[1], &[0x80])).expect("FLIPPT runs");
    assert_eq!(vm.zones[1].on_curve, vec![true, false, true]);
    run(&mut vm, &program(&[0, 2], &[0x82])).expect("FLIPRGOFF runs");
    assert_eq!(vm.zones[1].on_curve, vec![false; 3]);
    run(&mut vm, &program(&[1, 2], &[0x81])).expect("FLIPRGON runs");
    assert_eq!(vm.zones[1].on_curve, vec![false, true, true]);
    assert_eq!(run(&mut vm, &program(&[1, 5], &[0x81])), Err(Error::Range));
}

#[test]
fn interpolates_untouched_points() {
    let mut vm = vm_with(&[(0, 0), (50, 0), (100, 0), (150, 0), (-20, 0)]);
    vm.zones[1].current[2] = (200, 0);
    vm.zones[1].touched[0] = TOUCHED_X;
    vm.zones[1].touched[2] = TOUCHED_X;
    run(&mut vm, &[0x31]).expect("IUP runs");
    let expected = vec![(0, 0), (100, 0), (200, 0), (250, 0), (-20, 0)];
    assert_eq!(vm.zones[1].current, expected);
    // One touched point shifts its whole contour.
    let mut vm = vm_with(&[(0, 0), (0, 50), (0, 100)]);
    vm.zones[1].current[1] = (0, 60);
    vm.zones[1].touched[1] = TOUCHED_Y;
    run(&mut vm, &[0x30]).expect("IUP runs");
    assert_eq!(vm.zones[1].current, vec![(0, 10), (0, 60), (0, 110)]);
    // A contour without touched points stays.
    let still = moved(&[(0, 0), (9, 9)], &[0x31, 0x30]);
    assert_eq!(still, vec![(0, 0), (9, 9)]);
}

#[test]
fn applies_point_deltas_at_their_size() {
    // DELTAP1, DELTAP2 and DELTAP3 with the delta base set so that the size is 10 pixels per
    // em: 8 steps of 1/8 pixel up, or 8 down.
    for (op, range) in [(0x5D, 0), (0x71, 16), (0x72, 32)] {
        let base = 9 - range;
        let code = program(&[0x1F, 0, 0x10, 0, 2, base], &[0x5E, op]);
        assert_eq!(moved(&[(0, 0)], &code), vec![(0, 0)], "{op:#04x}");
        let up = program(&[0x1F, 0, 1, base], &[0x5E, op]);
        assert_eq!(moved(&[(0, 0)], &up), vec![(64, 0)], "{op:#04x}");
    }
    // At another size nothing moves; SDS sets the step.
    assert_eq!(
        moved(&[(0, 0)], &program(&[0x2F, 0, 1], &[0x5D])),
        vec![(0, 0)]
    );
    let fine = program(&[0x1F, 0, 1, 6], &[0x5F, 0x5D]);
    assert_eq!(moved(&[(0, 0)], &fine), vec![(8, 0)]);
    assert_eq!(stack(&program(&[0x1F, 9, 1], &[0x5D])), Err(Error::Range));
}

#[test]
fn applies_control_value_deltas_at_their_size() {
    for (op, range) in [(0x73, 0), (0x74, 16), (0x75, 32)] {
        let mut vm = vm_with(&[]);
        let code = program(&[0x18, 0, 0x17, 1, 2, 9 - range], &[0x5E, op]);
        run(&mut vm, &code).expect("DELTAC runs");
        assert_eq!(vm.cvt[..2], [72, 92], "{op:#04x}");
    }
    assert_eq!(stack(&program(&[0x18, 9, 1], &[0x73])), Err(Error::Range));
}

/// An interpreter in the device-width mode on `points`.
fn fine_vm(points: &[(i32, i32)]) -> Vm {
    let mut vm = vm_with(points);
    vm.x_grid = super::XGrid::Fine;
    vm
}

#[test]
fn rounds_along_x_to_the_fine_grid_in_the_device_width_mode() {
    // 37/64 pixel rounds to 36/64 on the 1/16 grid along x, and to a whole pixel along y.
    assert_eq!(
        run(&mut fine_vm(&[]), &program(&[37], &[0x68])),
        Ok(vec![36])
    );
    assert_eq!(
        run(&mut fine_vm(&[]), &program(&[37], &[0x00, 0x68])),
        Ok(vec![64])
    );
    assert_eq!(stack(&program(&[37], &[0x68])), Ok(vec![64]));
    // The cut-in is 1/16 of its value along x only.
    let mut vm = fine_vm(&[]);
    vm.program = Program::Glyph;
    assert_eq!(vm.cut_in(), vm.gs.cut_in / 16);
    vm.gs.freedom = (0, 0x4000);
    assert_eq!(vm.cut_in(), vm.gs.cut_in);
}

#[test]
fn keeps_the_fine_grid_while_the_freedom_vector_lies_along_x() {
    let mut vm = fine_vm(&[]);
    vm.program = Program::Glyph;
    // A slanted projection vector keeps the fine grid while the points move along x.
    vm.gs.projection = (0x3B21, 0x187E);
    assert_eq!(vm.cut_in(), vm.gs.cut_in / 16);
    assert_eq!(vm.round(37), 36);
    vm.gs.freedom = (0, 0x4000);
    assert_eq!(vm.round(37), 64);
}

#[test]
fn answers_get_info_in_the_device_width_mode() {
    let mut vm = fine_vm(&[]);
    assert_eq!(run(&mut vm, &program(&[1], &[0x88])), Ok(vec![37]));
    assert_eq!(run(&mut vm, &program(&[64], &[0x88])), Ok(vec![1 << 13]));
    assert_eq!(run(&mut vm, &program(&[1024], &[0x88])), Ok(vec![1 << 17]));
    assert_eq!(stack(&program(&[64], &[0x88])), Ok(vec![0]));
}

#[test]
fn keeps_the_outline_distance_in_msirp_beyond_the_cut_in() {
    let points = [(0, 0), (100, 0)];
    let x_after = |vm: &mut Vm, distance: i32| {
        vm.zones[1].current[1] = (100, 0);
        run(vm, &program(&[1, distance], &[0x3A])).expect("MSIRP runs");
        vm.zones[1].current[1].0
    };
    // The bi-level mode moves the point to the given distance.
    assert_eq!(x_after(&mut vm_with(&points), 300), 300);
    // The device-width mode keeps the outline's 100 for a distance beyond the cut-in, and
    // takes a distance within it.
    let mut vm = fine_vm(&points);
    assert_eq!(x_after(&mut vm, 300), 100);
    assert_eq!(x_after(&mut vm, 102), 102);
}

#[test]
fn leaves_out_shifts_in_functions_and_deltas_along_x_in_the_device_width_mode() {
    let moved = |vm: &mut Vm, code: &[u8]| {
        run(vm, code).expect("the program runs");
        vm.zones[1].current[0]
    };
    // The glyph's own shift stays in the mode.
    let shift = program(&[0, 32], &[0x38]);
    assert_eq!(moved(&mut vm_with(&[(0, 0)]), &shift), (32, 0));
    assert_eq!(moved(&mut fine_vm(&[(0, 0)]), &shift), (32, 0));
    // The same shift inside function 0 (PUSHB[1] 0 32, SHPIX), called from the glyph's
    // program, is left out.
    let with_function = |mut vm: Vm| {
        vm.functions[0] = Some(std::sync::Arc::from(&[0xB1, 0, 32, 0x38][..]));
        vm
    };
    let call = program(&[0], &[0x2B]);
    assert_eq!(
        moved(&mut with_function(vm_with(&[(0, 0)])), &call),
        (32, 0)
    );
    assert_eq!(moved(&mut with_function(fine_vm(&[(0, 0)])), &call), (0, 0));
    let delta = program(&[0x1F, 0, 1], &[0x5D]);
    assert_ne!(moved(&mut vm_with(&[(0, 0)]), &delta), (0, 0));
    assert_eq!(moved(&mut fine_vm(&[(0, 0)]), &delta), (0, 0));
    // Along y, on a point already touched along y, both stay.
    let mut vm = fine_vm(&[(0, 0)]);
    vm.zones[1].touched[0] = TOUCHED_Y;
    assert_eq!(moved(&mut vm, &program(&[0, 32], &[0x00, 0x38])), (0, 32));
}
