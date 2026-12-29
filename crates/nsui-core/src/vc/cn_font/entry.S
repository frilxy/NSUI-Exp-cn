.syntax unified
.arm
.section .text.entry,"ax"
.global entry
entry:
    ldr r1, fs_handle
    ldr r2, state
    b enter_c
fs_handle: .word 0
state: .word 0
enter_c:
    push {r4, lr}
    bl font_get
    pop {r4, pc}

.text
.global commands, send, release, memory
.type commands, %function
.type send, %function
.type release, %function
.type memory, %function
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
    push {r4, r5, r6, lr}
    ldr r5, [sp, #16]
    mov r4, #3
    cmp r0, #1
    moveq r4, #0
    svc #1
    cmp r5, #0
    strne r0, [r5]
    cmp r0, #0
    moveq r0, r1
    movne r0, #0
    pop {r4, r5, r6, pc}
