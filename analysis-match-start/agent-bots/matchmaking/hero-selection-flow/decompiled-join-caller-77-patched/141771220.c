// Entry: 141771220
// Requested addresses: 1417713a6
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_141771220(longlong *param_1,byte param_2,longlong param_3)

{
  int iVar1;
  char cVar2;
  uint uVar3;
  undefined4 uVar4;
  undefined8 uVar5;
  longlong lVar6;
  longlong lVar7;
  longlong lVar8;
  undefined8 *puVar9;
  uint uVar10;
  undefined1 auStack_38 [8];
  longlong alStack_30 [3];
  
  uVar5 = func_0x00014153d070();
  cVar2 = func_0x000141f72220(uVar5);
  if (cVar2 == '\0') {
    return;
  }
  lVar6 = func_0x000140b1c200(uVar5);
  FUN_141c56030(lVar6 + 0x30,alStack_30);
  uVar5 = (**(code **)(*param_1 + 0x160))(param_1);
  lVar7 = FUN_1416744e0(uVar5);
  lVar6 = 0;
  if (lVar7 != 0) {
    *(undefined4 *)(lVar7 + 0x1a4) = 0;
  }
  *(char *)(param_1 + 0xaf) = (char)param_1[0xaf] + -1;
  *(undefined1 *)(param_1 + 0xc0) = *(undefined1 *)(param_3 + 0x30);
  lVar7 = (**(code **)(*param_1 + 0x160))(param_1);
  lVar7 = *(longlong *)(lVar7 + 0x120);
  if (lVar7 != 0) {
    lVar8 = FUN_141ad0c00();
    if ((*(int *)(lVar8 + 0x38) <= *(int *)(*(longlong *)(lVar7 + 0x10) + 0x38)) &&
       (*(longlong *)
         (*(longlong *)(*(longlong *)(lVar7 + 0x10) + 0x30) + (longlong)*(int *)(lVar8 + 0x38) * 8)
        == lVar8 + 0x30)) {
      FUN_141754cf0(lVar7,param_1,param_3);
    }
  }
  uVar5 = (**(code **)(*param_1 + 0x160))(param_1);
  lVar7 = func_0x000143a637b0(uVar5,0);
  if (lVar7 != 0) {
    lVar8 = FUN_141b6f910();
    if (((*(int *)(lVar8 + 0x38) <= *(int *)(*(longlong *)(lVar7 + 0x10) + 0x38)) &&
        (*(longlong *)
          (*(longlong *)(*(longlong *)(lVar7 + 0x10) + 0x30) + (longlong)*(int *)(lVar8 + 0x38) * 8)
         == lVar8 + 0x30)) && (*(longlong **)(lVar7 + 0x318) != (longlong *)0x0)) {
      (**(code **)(**(longlong **)(lVar7 + 0x318) + 0x290))();
    }
  }
  if (0x59 < param_2) {
    if (*(char *)(param_3 + 0x30) != '\0') {
      FUN_14174acb0(param_1[199],0,1);
      FUN_14174b330(param_1[199],0);
    }
    uVar5 = (**(code **)(*param_1 + 0x160))(param_1);
    lVar7 = func_0x00014183ec60(uVar5);
    if (((lVar7 == 0) || (1 < (byte)(*(char *)(lVar7 + 0x823) + 0x9dU))) &&
       ((char)param_1[0xc0] == '\0')) {
      FUN_141ae0860(param_1,0,0);
      lVar7 = param_1[0x45];
      if (lVar7 != 0) {
        lVar8 = FUN_141aef960();
        if (((*(int *)(lVar8 + 0x38) <= *(int *)(*(longlong *)(lVar7 + 0x10) + 0x38)) &&
            (*(longlong *)
              (*(longlong *)(*(longlong *)(lVar7 + 0x10) + 0x30) +
              (longlong)*(int *)(lVar8 + 0x38) * 8) == lVar8 + 0x30)) &&
           (*(char *)(lVar7 + 0x459) != '\0')) {
          lVar7 = func_0x000143873ad0(param_1);
          if (lVar7 != 0) {
            lVar8 = FUN_141b9e190();
            if ((*(int *)(lVar8 + 0x38) <= *(int *)(*(longlong *)(lVar7 + 0x10) + 0x38)) &&
               (*(longlong *)
                 (*(longlong *)(*(longlong *)(lVar7 + 0x10) + 0x30) +
                 (longlong)*(int *)(lVar8 + 0x38) * 8) == lVar8 + 0x30)) {
              iVar1 = *(int *)(lVar7 + 0xc);
              if (iVar1 < _DAT_1461958d4) {
                uVar10 = iVar1 >> 0x1f & 0xffff;
                uVar3 = iVar1 + uVar10;
                lVar6 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar3 >> 0x10) * 8) +
                        (longlong)(int)((uVar3 & 0xffff) - uVar10) * 0x18;
              }
              if ((*(uint *)(lVar6 + 8) >> 0x1d & 1) == 0) {
                func_0x00014167dd90(param_1[0xe6],lVar7);
              }
            }
          }
          goto LAB_14177156d;
        }
      }
      FUN_141ae0db0(param_1);
    }
    goto LAB_14177156d;
  }
  if ((param_1[0xcc] == 0) || (lVar6 = FUN_141afcd00(), lVar6 == 0)) {
LAB_1417714ca:
    lVar7 = 0;
  }
  else {
    lVar7 = param_1[0xcc];
    if ((*(int *)(lVar7 + 0x38) < *(int *)(lVar6 + 0x38)) ||
       (*(longlong *)(*(longlong *)(lVar7 + 0x30) + (longlong)*(int *)(lVar6 + 0x38) * 8) !=
        lVar6 + 0x30)) goto LAB_1417714ca;
  }
  lVar6 = (**(code **)(*param_1 + 0x160))(param_1);
  if (lVar6 == 0) {
    param_1[0xd0] = 0;
    goto LAB_14177156d;
  }
  lVar6 = FUN_14314c420(lVar6,lVar7,0);
  if (lVar6 == 0) {
LAB_14177151a:
    lVar6 = 0;
  }
  else {
    lVar7 = FUN_141afcd00();
    if ((*(int *)(*(longlong *)(lVar6 + 0x10) + 0x38) < *(int *)(lVar7 + 0x38)) ||
       (*(longlong *)
         (*(longlong *)(*(longlong *)(lVar6 + 0x10) + 0x30) + (longlong)*(int *)(lVar7 + 0x38) * 8)
        != lVar7 + 0x30)) goto LAB_14177151a;
  }
  param_1[0xd0] = lVar6;
  if (lVar6 != 0) {
    puVar9 = (undefined8 *)FUN_141d7df70(auStack_38,&UNK_144bc1500,1);
    uVar4 = FUN_141a594e0(param_1,*puVar9,0,0);
    func_0x00014313b830(param_1[0xd0],uVar4);
  }
LAB_14177156d:
  if (alStack_30[0] != 0) {
    FUN_141ca4720();
  }
  return;
}


