
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_1417aa470(longlong *param_1,undefined1 param_2)

{
  bool bVar1;
  char cVar2;
  int iVar3;
  longlong lVar4;
  undefined8 uVar5;
  undefined8 *puVar6;
  longlong lVar7;
  undefined4 uVar8;
  longlong *plStackX_8;
  
  *(undefined1 *)((longlong)param_1 + 0x42a) = param_2;
  lVar4 = FUN_14361e4a0(param_1,0);
  if (lVar4 == param_1[0x1c]) {
    uVar5 = (**(code **)(*param_1 + 0x160))(param_1);
    iVar3 = FUN_143a676e0(uVar5);
    if (iVar3 != 1) {
      bVar1 = true;
      uVar5 = FUN_1414454e0(param_1);
      FUN_14145ee80(uVar5,*(undefined1 *)((longlong)param_1 + 0x42a));
      cVar2 = *(char *)((longlong)param_1 + 0x42a);
      uVar5 = (**(code **)(*param_1 + 0x160))(param_1);
      iVar3 = FUN_143a676e0(uVar5);
      if ((iVar3 != 1) && (param_1[0xd7] != 0)) {
        if (cVar2 == '\x01') {
code_r0x0001417aa51d:
          uVar8 = 0;
        }
        else {
          cVar2 = FUN_141a66420(param_1);
          if (cVar2 != '\0') goto code_r0x0001417aa51d;
          uVar8 = _UNK_1444fa29c;
        }
        puVar6 = (undefined8 *)FUN_141d7e0a0(&plStackX_8,&UNK_144bc3768,1);
        FUN_1436cddb0(param_1,param_1[0xd7],*puVar6,uVar8);
      }
      uVar5 = (**(code **)(*param_1 + 0x160))(param_1);
      lVar4 = FUN_141674a70(uVar5);
      if (lVar4 != 0) {
        FUN_141676ae0(lVar4);
      }
      goto code_r0x0001417aa577;
    }
  }
  bVar1 = false;
code_r0x0001417aa577:
  lVar4 = (**(code **)(*param_1 + 0x160))(param_1);
  lVar4 = *(longlong *)(lVar4 + 0x120);
  if (lVar4 != 0) {
    lVar7 = FUN_141ad0c00();
    if ((*(int *)(lVar7 + 0x38) <= *(int *)(*(longlong *)(lVar4 + 0x10) + 0x38)) &&
       (*(longlong *)
         (*(longlong *)(*(longlong *)(lVar4 + 0x10) + 0x30) + (longlong)*(int *)(lVar7 + 0x38) * 8)
        == lVar7 + 0x30)) {
      if (bVar1) {
        FUN_141828340(*(undefined8 *)(lVar4 + 0x290),param_1,
                      *(undefined1 *)((longlong)param_1 + 0x42a));
      }
      plStackX_8 = param_1;
      FUN_140be68a0(*(longlong *)(lVar4 + 0x270) + 0x150,&plStackX_8);
    }
  }
  return;
}

