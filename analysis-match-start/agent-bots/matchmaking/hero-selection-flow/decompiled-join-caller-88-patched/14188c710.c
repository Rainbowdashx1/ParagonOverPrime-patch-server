// Entry: 14188c710
// Requested addresses: 14188c7d6
// Status: ok

void FUN_14188c710(longlong *param_1)

{
  undefined8 *puVar1;
  undefined8 uVar2;
  longlong lVar3;
  longlong lVar4;
  longlong lVar5;
  undefined1 auStackX_8 [8];
  
  puVar1 = (undefined8 *)FUN_141d7df70(auStackX_8,&UNK_144bc13b0,1);
  uVar2 = FUN_1415349d0(param_1);
  FUN_141553100(uVar2,*puVar1);
  uVar2 = (**(code **)(*param_1 + 0x160))(param_1);
  lVar3 = FUN_14361e4a0(uVar2,0);
  if (lVar3 != 0) {
    lVar4 = FUN_141adcbd0();
    if (((*(int *)(lVar4 + 0x38) <= *(int *)(*(longlong *)(lVar3 + 0x10) + 0x38)) &&
        (*(longlong *)
          (*(longlong *)(*(longlong *)(lVar3 + 0x10) + 0x30) + (longlong)*(int *)(lVar4 + 0x38) * 8)
         == lVar4 + 0x30)) && (lVar4 = *(longlong *)(lVar3 + 0x228), lVar4 != 0)) {
      lVar5 = FUN_141aef960();
      if (((*(int *)(lVar5 + 0x38) <= *(int *)(*(longlong *)(lVar4 + 0x10) + 0x38)) &&
          (*(longlong *)
            (*(longlong *)(*(longlong *)(lVar4 + 0x10) + 0x30) +
            (longlong)*(int *)(lVar5 + 0x38) * 8) == lVar5 + 0x30)) &&
         ((*(char *)(lVar4 + 0x459) == '\0' && ((char)param_1[0x56] == '\x01')))) {
        FUN_141ae0860(lVar3,0,0);
      }
    }
  }
  return;
}


