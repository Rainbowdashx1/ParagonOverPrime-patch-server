// Entry: 14155bda0
// Requested addresses: 14155bda0
// Status: ok

void FUN_14155bda0(longlong param_1)

{
  longlong lVar1;
  longlong lVar2;
  undefined8 uVar3;
  undefined1 auStack_18 [16];
  
  lVar1 = FUN_14361e4a0(param_1,0);
  if (lVar1 != 0) {
    lVar2 = FUN_141adcbd0();
    if ((*(int *)(lVar2 + 0x38) <= *(int *)(*(longlong *)(lVar1 + 0x10) + 0x38)) &&
       (*(longlong *)
         (*(longlong *)(*(longlong *)(lVar1 + 0x10) + 0x30) + (longlong)*(int *)(lVar2 + 0x38) * 8)
        == lVar2 + 0x30)) {
      uVar3 = FUN_140805450(auStack_18,param_1 + 0x288);
      FUN_14175bfb0(lVar1,uVar3,0,*(undefined1 *)(param_1 + 0x281),0);
    }
  }
  FUN_141529480(param_1,1);
  lVar1 = FUN_14153d080(param_1);
  *(undefined1 *)(lVar1 + 0x234) = 0;
  return;
}


