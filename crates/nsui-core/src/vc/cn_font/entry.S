.syntax unified
.arm
.section .text.entry,"ax"
.global entry
entry:
    ldr r1, fs_handle
    ldr r2, state
    b font_get
fs_handle: .word 0
state: .word 0

.text
.global commands, send, release, memory
commands:
    mrc p15, 0, r0, c13, c0, 3
    add r0, r0, #128
    bx lr
send:
    svc #0x32
    bx lr
release:
    svc #0x23
    bx lr
memory:
    push {r4, lr}
    mov r4, #3
    svc #1
    cmp r0, #0
    moveq r0, r1
    movne r0, #0
    pop {r4, pc}
