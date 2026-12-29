// Requested: 141f54b00
// Entry: 141f54b00
// End: 141f54c74
// Status: ok

void FUN_141f54b00(longlong param_1,longlong *param_2)

{
  undefined4 *puVar1;
  longlong *plVar2;
  undefined1 *puVar3;
  int iVar4;
  ulonglong uStackX_8;
  
  FUN_141e18710();
  uStackX_8 = *(ulonglong *)(param_1 + 0x38) & 0xfff7ffefbffffdff;
  puVar1 = *(undefined4 **)param_2[1];
  if ((undefined4 *)((undefined8 *)param_2[1])[1] < puVar1 + 1) {
    if ((*(byte *)((longlong)param_2 + 0x29) & 0x20) == 0) {
      (**(code **)(*param_2 + 0x150))(param_2,(undefined4 *)(param_1 + 0x30),4);
    }
    else {
      FUN_141d78c90(param_2);
    }
  }
  else {
    *(undefined4 *)(param_1 + 0x30) = *puVar1;
    *(longlong *)param_2[1] = *(longlong *)param_2[1] + 4;
  }
  plVar2 = (longlong *)param_2[1];
  if ((ulonglong *)plVar2[1] < (ulonglong *)*plVar2 + 1) {
    if ((*(byte *)((longlong)param_2 + 0x29) & 0x20) == 0) {
      (**(code **)(*param_2 + 0x150))(param_2,&uStackX_8,8);
    }
    else {
      FUN_141d78cf0(param_2,&uStackX_8);
    }
  }
  else {
    uStackX_8 = *(ulonglong *)*plVar2;
    *plVar2 = *plVar2 + 8;
  }
  if ((*(byte *)(param_2 + 5) & 1) != 0) {
    *(ulonglong *)(param_1 + 0x38) = *(ulonglong *)(param_1 + 0x38) & 0x8001040000200;
    *(ulonglong *)(param_1 + 0x38) = *(ulonglong *)(param_1 + 0x38) | uStackX_8 & 0xfff7ffefbffffdff
    ;
  }
  (**(code **)(*param_2 + 0x140))(param_2,param_1 + 0x48);
  if ((*(byte *)(param_2 + 5) & 1) != 0) {
    *(undefined4 *)(param_1 + 0x44) = 0;
    *(undefined8 *)(param_1 + 0x60) = 0;
  }
  (**(code **)(*param_2 + 0x1d8))(param_2,0x145df2940);
  if (((*(byte *)(param_2 + 5) & 2) == 0) &&
     (iVar4 = FUN_141d735e0(param_2,0x145df2940), iVar4 < 0x15)) {
    return;
  }
  puVar3 = *(undefined1 **)param_2[1];
  if ((undefined1 *)((undefined8 *)param_2[1])[1] < puVar3 + 1) {
    (**(code **)(*param_2 + 0x150))(param_2,(undefined1 *)(param_1 + 0x42),1);
    return;
  }
  *(undefined1 *)(param_1 + 0x42) = *puVar3;
  *(longlong *)param_2[1] = *(longlong *)param_2[1] + 1;
  return;
}

