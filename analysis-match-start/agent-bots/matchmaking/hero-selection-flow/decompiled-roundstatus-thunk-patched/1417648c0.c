// Entry: 1417648c0
// Requested addresses: 141764952
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_1417648c0(longlong *param_1,undefined8 *param_2,byte param_3,longlong param_4)

{
  int iVar1;
  char cVar2;
  uint uVar3;
  undefined4 uVar4;
  undefined8 uVar5;
  longlong lVar6;
  longlong lVar7;
  undefined8 *puVar8;
  uint uVar9;
  longlong lVar10;
  undefined1 auStack_38 [8];
  longlong lStack_30;
  undefined8 uStack_28;
  int iStack_20;
  undefined4 uStack_1c;
  
  uStack_28 = 0;
  iStack_20 = *(int *)(param_2 + 1);
  lVar10 = (longlong)iStack_20;
  uVar5 = *param_2;
  if (iStack_20 == 0) {
    uStack_1c = 0;
  }
  else {
    FUN_1408132f0(&uStack_28,iStack_20,0);
    func_0x0001443f7454(uStack_28,uVar5,lVar10 * 2);
  }
  FUN_141938800(_DAT_1460a3d40,&uStack_28);
  uVar5 = func_0x00014153d070();
  cVar2 = func_0x000141f72220(uVar5);
  if (cVar2 == '\0') {
    return;
  }
  lVar10 = func_0x000140b1c200(uVar5);
  FUN_141c56030(lVar10 + 0x30,&lStack_30);
  uVar5 = (**(code **)(*param_1 + 0x160))(param_1);
  lVar6 = FUN_1416744e0(uVar5);
  lVar10 = 0;
  if (lVar6 != 0) {
    *(undefined4 *)(lVar6 + 0x1a4) = 0;
  }
  *(char *)(param_1 + 0xaf) = (char)param_1[0xaf] + -1;
  *(undefined1 *)(param_1 + 0xc0) = *(undefined1 *)(param_4 + 0x30);
  lVar6 = (**(code **)(*param_1 + 0x160))(param_1);
  lVar6 = *(longlong *)(lVar6 + 0x120);
  if (lVar6 != 0) {
    lVar7 = FUN_141ad0c00();
    if ((*(int *)(lVar7 + 0x38) <= *(int *)(*(longlong *)(lVar6 + 0x10) + 0x38)) &&
       (*(longlong *)
         (*(longlong *)(*(longlong *)(lVar6 + 0x10) + 0x30) + (longlong)*(int *)(lVar7 + 0x38) * 8)
        == lVar7 + 0x30)) {
      FUN_141754cf0(lVar6,param_1,param_4);
    }
  }
  uVar5 = (**(code **)(*param_1 + 0x160))(param_1);
  lVar6 = func_0x000143a637b0(uVar5,0);
  if (lVar6 != 0) {
    lVar7 = FUN_141b6f910();
    if (((*(int *)(lVar7 + 0x38) <= *(int *)(*(longlong *)(lVar6 + 0x10) + 0x38)) &&
        (*(longlong *)
          (*(longlong *)(*(longlong *)(lVar6 + 0x10) + 0x30) + (longlong)*(int *)(lVar7 + 0x38) * 8)
         == lVar7 + 0x30)) && (*(longlong **)(lVar6 + 0x318) != (longlong *)0x0)) {
      (**(code **)(**(longlong **)(lVar6 + 0x318) + 0x290))();
    }
  }
  if (0x59 < param_3) {
    if (*(char *)(param_4 + 0x30) != '\0') {
      FUN_14174acb0(param_1[199],0,1);
      FUN_14174b330(param_1[199],0);
    }
    uVar5 = (**(code **)(*param_1 + 0x160))(param_1);
    lVar6 = func_0x00014183ec60(uVar5);
    if (((lVar6 == 0) || (1 < (byte)(*(char *)(lVar6 + 0x823) + 0x9dU))) &&
       ((char)param_1[0xc0] == '\0')) {
      FUN_141ae0860(param_1,0,0);
      lVar6 = param_1[0x45];
      if (lVar6 != 0) {
        lVar7 = FUN_141aef960();
        if (((*(int *)(lVar7 + 0x38) <= *(int *)(*(longlong *)(lVar6 + 0x10) + 0x38)) &&
            (*(longlong *)
              (*(longlong *)(*(longlong *)(lVar6 + 0x10) + 0x30) +
              (longlong)*(int *)(lVar7 + 0x38) * 8) == lVar7 + 0x30)) &&
           (*(char *)(lVar6 + 0x459) != '\0')) {
          lVar6 = func_0x000143873ad0(param_1);
          if (lVar6 != 0) {
            lVar7 = FUN_141b9e190();
            if ((*(int *)(lVar7 + 0x38) <= *(int *)(*(longlong *)(lVar6 + 0x10) + 0x38)) &&
               (*(longlong *)
                 (*(longlong *)(*(longlong *)(lVar6 + 0x10) + 0x30) +
                 (longlong)*(int *)(lVar7 + 0x38) * 8) == lVar7 + 0x30)) {
              iVar1 = *(int *)(lVar6 + 0xc);
              if (iVar1 < _DAT_1461958d4) {
                uVar9 = iVar1 >> 0x1f & 0xffff;
                uVar3 = iVar1 + uVar9;
                lVar10 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar3 >> 0x10) * 8) +
                         (longlong)(int)((uVar3 & 0xffff) - uVar9) * 0x18;
              }
              if ((*(uint *)(lVar10 + 8) >> 0x1d & 1) == 0) {
                func_0x00014167dd90(param_1[0xe6],lVar6);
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
  if ((param_1[0xcc] == 0) || (lVar10 = FUN_141afcd00(), lVar10 == 0)) {
LAB_1417714ca:
    lVar6 = 0;
  }
  else {
    lVar6 = param_1[0xcc];
    if ((*(int *)(lVar6 + 0x38) < *(int *)(lVar10 + 0x38)) ||
       (*(longlong *)(*(longlong *)(lVar6 + 0x30) + (longlong)*(int *)(lVar10 + 0x38) * 8) !=
        lVar10 + 0x30)) goto LAB_1417714ca;
  }
  lVar10 = (**(code **)(*param_1 + 0x160))(param_1);
  if (lVar10 == 0) {
    param_1[0xd0] = 0;
    goto LAB_14177156d;
  }
  lVar10 = FUN_14314c420(lVar10,lVar6,0);
  if (lVar10 == 0) {
LAB_14177151a:
    lVar10 = 0;
  }
  else {
    lVar6 = FUN_141afcd00();
    if ((*(int *)(*(longlong *)(lVar10 + 0x10) + 0x38) < *(int *)(lVar6 + 0x38)) ||
       (*(longlong *)
         (*(longlong *)(*(longlong *)(lVar10 + 0x10) + 0x30) + (longlong)*(int *)(lVar6 + 0x38) * 8)
        != lVar6 + 0x30)) goto LAB_14177151a;
  }
  param_1[0xd0] = lVar10;
  if (lVar10 != 0) {
    puVar8 = (undefined8 *)FUN_141d7df70(auStack_38,&UNK_144bc1500,1);
    uVar4 = FUN_141a594e0(param_1,*puVar8,0,0);
    func_0x00014313b830(param_1[0xd0],uVar4);
  }
LAB_14177156d:
  if (lStack_30 != 0) {
    FUN_141ca4720();
  }
  return;
}


