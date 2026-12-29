// Function: FUN_141884380
// Entry: 141884380
// Status: ok

/* WARNING: Removing unreachable block (ram,0x0001418845fb) */
/* WARNING: Removing unreachable block (ram,0x000141884621) */
/* WARNING: Removing unreachable block (ram,0x000141884645) */

void FUN_141884380(longlong param_1,undefined8 param_2,undefined8 param_3,undefined8 param_4)

{
  longlong *plVar1;
  longlong *plVar2;
  longlong lVar3;
  uint uVar4;
  longlong *plVar5;
  longlong lVar6;
  undefined8 *puVar7;
  int iVar8;
  uint uVar9;
  longlong *plVar10;
  int iVar11;
  undefined1 auStackX_10 [8];
  undefined4 uStack_4c;
  
  func_0x000141596740();
  plVar10 = (longlong *)(param_1 + 0x300);
  *(undefined4 *)(param_1 + 0x308) = 0;
  iVar11 = 0;
  iVar8 = 0;
  if (*(int *)(param_1 + 0x30c) != 0) {
    FUN_140864850(plVar10,0);
    iVar11 = *(int *)(param_1 + 0x308);
    iVar8 = *(int *)(param_1 + 0x30c);
  }
  *(int *)(param_1 + 0x308) = iVar11 + 1;
  if (iVar8 < iVar11 + 1) {
    FUN_1408133f0(plVar10,iVar11);
  }
  *(undefined8 *)(*plVar10 + (longlong)iVar11 * 8) = *(undefined8 *)(param_1 + 0x298);
  iVar11 = *(int *)(param_1 + 0x308);
  *(int *)(param_1 + 0x308) = iVar11 + 1;
  if (*(int *)(param_1 + 0x30c) < iVar11 + 1) {
    FUN_1408133f0(plVar10,iVar11);
  }
  *(undefined8 *)(*plVar10 + (longlong)iVar11 * 8) = *(undefined8 *)(param_1 + 0x2a0);
  iVar11 = *(int *)(param_1 + 0x308);
  *(int *)(param_1 + 0x308) = iVar11 + 1;
  if (*(int *)(param_1 + 0x30c) < iVar11 + 1) {
    FUN_1408133f0(plVar10,iVar11);
  }
  *(undefined8 *)(*plVar10 + (longlong)iVar11 * 8) = *(undefined8 *)(param_1 + 0x2a8);
  iVar11 = *(int *)(param_1 + 0x308);
  *(int *)(param_1 + 0x308) = iVar11 + 1;
  if (*(int *)(param_1 + 0x30c) < iVar11 + 1) {
    FUN_1408133f0(plVar10,iVar11);
  }
  *(undefined8 *)(*plVar10 + (longlong)iVar11 * 8) = *(undefined8 *)(param_1 + 0x2b0);
  iVar11 = *(int *)(param_1 + 0x308);
  *(int *)(param_1 + 0x308) = iVar11 + 1;
  if (*(int *)(param_1 + 0x30c) < iVar11 + 1) {
    FUN_1408133f0(plVar10,iVar11);
  }
  *(undefined8 *)(*plVar10 + (longlong)iVar11 * 8) = *(undefined8 *)(param_1 + 0x2b8);
  plVar10 = (longlong *)*plVar10;
  plVar2 = plVar10 + *(int *)(param_1 + 0x308);
  for (; plVar10 != plVar2; plVar10 = plVar10 + 1) {
    lVar6 = 0;
    lVar3 = *plVar10;
    if (lVar3 != 0) {
      iVar11 = *(int *)(lVar3 + 0xc);
      if (iVar11 < iRam00000001461958d4) {
        uVar9 = iVar11 >> 0x1f & 0xffff;
        uVar4 = iVar11 + uVar9;
        lVar6 = *(longlong *)(lRam00000001461958c0 + (longlong)((int)uVar4 >> 0x10) * 8) +
                (longlong)(int)((uVar4 & 0xffff) - uVar9) * 0x18;
      }
      if ((*(uint *)(lVar6 + 8) >> 0x1d & 1) == 0) {
        plVar1 = (longlong *)(lVar3 + 0x3b8);
        plVar5 = (longlong *)FUN_141cb53c0(0,0x30,0,param_4,0,0);
        if (plVar5 != (longlong *)0x0) {
          *plVar5 = (longlong)&UNK_1444f7988;
          lVar6 = func_0x000141c467c0();
          plVar5[2] = lVar6;
          *plVar5 = (longlong)&UNK_144b837a0;
          FUN_141f88ac0(plVar5 + 3,param_1);
          *(undefined4 *)(plVar5 + 4) = 0x4188ee10;
          *(undefined4 *)((longlong)plVar5 + 0x24) = 1;
          *(undefined4 *)(plVar5 + 5) = 0;
          *(undefined4 *)((longlong)plVar5 + 0x2c) = uStack_4c;
          FUN_140807ca0(plVar1,1);
          (**(code **)(*plVar5 + 0x38))(plVar5,auStackX_10);
          iVar11 = *(int *)(lVar3 + 0x3c0);
          *(int *)(lVar3 + 0x3c0) = iVar11 + 1;
          if (*(int *)(lVar3 + 0x3c4) < iVar11 + 1) {
            FUN_140813630(plVar1,iVar11);
          }
          puVar7 = (undefined8 *)((longlong)iVar11 * 0x10 + *plVar1);
          *puVar7 = plVar5;
          *(undefined4 *)(puVar7 + 1) = 3;
        }
        FUN_141590a70(lVar3);
        *(longlong *)(lVar3 + 0x3d0) = param_1;
      }
    }
  }
  return;
}


