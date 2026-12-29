// Function: FUN_141668260
// Entry: 141668260
// Status: ok

void FUN_141668260(longlong param_1,byte param_2,int param_3)

{
  int iVar1;
  longlong lVar2;
  char cVar3;
  uint uVar4;
  undefined8 uVar5;
  longlong *plVar6;
  longlong lVar7;
  longlong *plVar8;
  undefined8 *puVar9;
  uint uVar10;
  longlong lVar11;
  longlong *plVar12;
  int iVar13;
  int iVar14;
  longlong *plStackX_8;
  byte abStackX_10 [16];
  undefined1 auStackX_20 [8];
  longlong lStack_a8;
  undefined8 uStack_a0;
  longlong lStack_98;
  undefined4 uStack_90;
  undefined4 uStack_8c;
  undefined1 auStack_88 [80];
  
  abStackX_10[0] = param_2;
  FUN_141a9c690();
  uVar5 = FUN_141a9c690();
  func_0x000141e329b0(uVar5,&plStackX_8,param_2);
  FUN_141d8d130(&plStackX_8,&lStack_a8);
  plStackX_8 = &lStack_98;
  lStack_98 = lStack_a8;
  lStack_a8 = 0;
  uStack_90 = (undefined4)uStack_a0;
  uStack_8c = uStack_a0._4_4_;
  uStack_a0 = 0;
  if (*(byte *)(param_1 + 0x1f8) < param_2) {
    *(byte *)(param_1 + 0x1f8) = param_2;
    if (param_3 == -1) {
      param_3 = FUN_141674550(param_1,param_2);
    }
    *(int *)(param_1 + 0x188) = param_3;
    plVar6 = (longlong *)FUN_14144ab20(param_1,5);
    if (plVar6 != (longlong *)0x0) {
      FUN_14145c650(plVar6,1,param_2);
      (**(code **)(*plVar6 + 0x18))(plVar6);
    }
    switch(param_2) {
    case 0x14:
      if (*(char *)(*(longlong *)(param_1 + 0x118) + 0x368) == '\x03') {
        FUN_14167e280(param_1);
        FUN_14165a1a0(param_1 + 0x1a8,&plStackX_8,abStackX_10,0);
        FUN_141687480(param_1);
        FUN_141668260(param_1,0x32,0xffffffff);
      }
      break;
    case 0x1e:
      iVar14 = 0;
      iVar13 = 0;
      plVar12 = *(longlong **)(*(longlong *)(param_1 + 0x118) + 0x238);
      plVar6 = plVar12 + *(int *)(*(longlong *)(param_1 + 0x118) + 0x240);
      for (; plVar12 != plVar6; plVar12 = plVar12 + 1) {
        lVar2 = *plVar12;
        if (lVar2 != 0) {
          lVar11 = FUN_141aef960();
          if ((*(int *)(lVar11 + 0x38) <= *(int *)(*(longlong *)(lVar2 + 0x10) + 0x38)) &&
             (*(longlong *)
               (*(longlong *)(*(longlong *)(lVar2 + 0x10) + 0x30) +
               (longlong)*(int *)(lVar11 + 0x38) * 8) == lVar11 + 0x30)) {
            iVar1 = *(int *)(lVar2 + 0xc);
            if (iVar1 < iRam00000001461958d4) {
              uVar10 = iVar1 >> 0x1f & 0xffff;
              uVar4 = iVar1 + uVar10;
              lVar11 = *(longlong *)(lRam00000001461958c0 + (longlong)((int)uVar4 >> 0x10) * 8) +
                       (longlong)(int)((uVar4 & 0xffff) - uVar10) * 0x18;
            }
            else {
              lVar11 = 0;
            }
            if ((*(uint *)(lVar11 + 8) >> 0x1d & 1) == 0) {
              if (*(char *)(lVar2 + 0x42a) == '\x01') {
                iVar14 = iVar14 + 1;
              }
              else if (*(char *)(lVar2 + 0x42a) == '\x02') {
                iVar13 = iVar13 + 1;
              }
            }
          }
        }
      }
      *(undefined4 *)(param_1 + 800) = 1;
      if (iVar13 <= iVar14) {
        iVar13 = iVar14;
      }
      *(int *)(param_1 + 0x324) = iVar13;
      FUN_141666560(param_1,1);
      FUN_141bbd1b0(param_1,*(undefined4 *)(param_1 + 800));
      break;
    case 0x3c:
      *(char *)(param_1 + 0x2c8) = *(char *)(param_1 + 0x2c8) + '\x01';
      *(undefined1 *)(param_1 + 0x2c9) = 1;
      FUN_141441b60(param_1 + 0x2a0);
      uVar5 = FUN_14165bdd0(auStack_88,param_1 + 0x2a0);
      FUN_141bbdc70(param_1,uVar5);
    case 0x32:
      FUN_141bbd120(param_1);
      break;
    case 0x46:
      cVar3 = FUN_141a65c80(param_1,0x140000008);
      if ((cVar3 != '\0') || (cVar3 = FUN_141a65c80(param_1,9), cVar3 != '\0')) {
        plVar12 = *(longlong **)(*(longlong *)(param_1 + 0x118) + 0x238);
        plVar6 = plVar12 + *(int *)(*(longlong *)(param_1 + 0x118) + 0x240);
        for (; plVar12 != plVar6; plVar12 = plVar12 + 1) {
          lVar2 = *plVar12;
          if (lVar2 != 0) {
            lVar11 = FUN_141aef960();
            if ((*(int *)(lVar11 + 0x38) <= *(int *)(*(longlong *)(lVar2 + 0x10) + 0x38)) &&
               (*(longlong *)
                 (*(longlong *)(*(longlong *)(lVar2 + 0x10) + 0x30) +
                 (longlong)*(int *)(lVar11 + 0x38) * 8) == lVar11 + 0x30)) {
              iVar14 = *(int *)(lVar2 + 0xc);
              if (iVar14 < iRam00000001461958d4) {
                uVar10 = iVar14 >> 0x1f & 0xffff;
                uVar4 = iVar14 + uVar10;
                lVar11 = *(longlong *)(lRam00000001461958c0 + (longlong)((int)uVar4 >> 0x10) * 8) +
                         (longlong)(int)((uVar4 & 0xffff) - uVar10) * 0x18;
              }
              else {
                lVar11 = 0;
              }
              if (((*(uint *)(lVar11 + 8) >> 0x1d & 1) == 0) &&
                 ((*(byte *)(lVar2 + 0x22a) & 8) != 0)) {
                puVar9 = (undefined8 *)func_0x00014178f2a0(lVar2,auStackX_20);
                uVar5 = FUN_14153bcd0(param_1);
                FUN_141537630(uVar5,&plStackX_8,*puVar9);
                func_0x0001417aa2b0(lVar2,plStackX_8);
              }
            }
          }
        }
      }
      break;
    case 0x50:
      plVar12 = *(longlong **)(*(longlong *)(param_1 + 0x118) + 0x238);
      plVar6 = plVar12 + *(int *)(*(longlong *)(param_1 + 0x118) + 0x240);
      for (; plVar12 != plVar6; plVar12 = plVar12 + 1) {
        lVar2 = *plVar12;
        if (lVar2 != 0) {
          lVar7 = FUN_141aef960();
          lVar11 = *(longlong *)(lVar2 + 0x10);
          if ((*(int *)(lVar7 + 0x38) <= *(int *)(lVar11 + 0x38)) &&
             (*(longlong *)(*(longlong *)(lVar11 + 0x30) + (longlong)*(int *)(lVar7 + 0x38) * 8) ==
              lVar7 + 0x30)) {
            iVar14 = *(int *)(lVar2 + 0xc);
            if (iVar14 < iRam00000001461958d4) {
              uVar10 = iVar14 >> 0x1f & 0xffff;
              uVar4 = iVar14 + uVar10;
              lVar11 = (longlong)((int)uVar4 >> 0x10);
              lVar7 = *(longlong *)(lRam00000001461958c0 + lVar11 * 8) +
                      (longlong)(int)((uVar4 & 0xffff) - uVar10) * 0x18;
            }
            else {
              lVar7 = 0;
            }
            if (((((*(uint *)(lVar7 + 8) >> 0x1d & 1) == 0) && (*(char *)(lVar2 + 0x459) == '\0'))
                && ((*(byte *)(lVar2 + 0x22a) & 8) == 0)) &&
               (plVar8 = (longlong *)
                         FUN_14144ace0(lVar2,CONCAT71((int7)((ulonglong)lVar11 >> 8),0xc)),
               plVar8 != (longlong *)0x0)) {
              puVar9 = (undefined8 *)func_0x00014178f2a0(lVar2,&plStackX_8);
              FUN_14145c750(plVar8,1,*puVar9);
              puVar9 = (undefined8 *)FUN_14178f2c0(lVar2,auStackX_20);
              FUN_14145c750(plVar8,2,*puVar9);
              (**(code **)(*plVar8 + 0x18))(plVar8);
            }
          }
        }
      }
      break;
    case 100:
      if (*(longlong *)(param_1 + 0xa8) == 0) {
        FUN_1434d1aa0(param_1);
      }
    }
    FUN_14167e280(param_1);
    FUN_14165a1a0(param_1 + 0x1a8,&plStackX_8,abStackX_10,0);
    FUN_141687480(param_1);
  }
  if (lStack_98 != 0) {
    FUN_141ca4720();
  }
  return;
}


