// Requested: 141676b60
// Entry: 141676b60
// End: 1416773b9
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_141676b60(longlong param_1,longlong param_2,char param_3)

{
  int *piVar1;
  longlong *plVar2;
  char cVar3;
  uint uVar4;
  int iVar5;
  undefined8 uVar6;
  longlong lVar7;
  longlong *plVar8;
  longlong *plVar9;
  longlong *plVar10;
  longlong lVar11;
  uint uVar12;
  longlong lVar13;
  undefined8 *puVar14;
  int iVar15;
  int iVar16;
  bool bVar17;
  longlong *plStackX_20;
  longlong *plStack_c8;
  undefined8 uStack_c0;
  longlong *plStack_b8;
  undefined8 uStack_b0;
  undefined8 *puStack_a8;
  longlong lStack_a0;
  undefined8 uStack_98;
  undefined8 uStack_88;
  int iStack_80;
  undefined4 uStack_7c;
  undefined8 uStack_78;
  int iStack_70;
  undefined4 uStack_6c;
  undefined1 auStack_68 [8];
  undefined1 auStack_60 [8];
  undefined1 auStack_58 [8];
  longlong *plStack_50;
  
  if (*(char *)(param_1 + 0x1f8) == '<') {
    if (param_2 != 0) {
      iVar5 = *(int *)(param_2 + 0xc);
      if (iVar5 < _DAT_1461958d4) {
        uVar12 = iVar5 >> 0x1f & 0xffff;
        uVar4 = iVar5 + uVar12;
        lVar11 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar4 >> 0x10) * 8) +
                 (longlong)(int)((uVar4 & 0xffff) - uVar12) * 0x18;
      }
      else {
        lVar11 = 0;
      }
      if (((*(uint *)(lVar11 + 8) >> 0x1d & 1) == 0) &&
         (lVar11 = (longlong)*(int *)(param_1 + 0x2b0), *(int *)(param_1 + 0x2b0) != 0)) {
        iVar16 = 0;
        plStackX_20 = (longlong *)((ulonglong)plStackX_20 & 0xffffffff00000000);
        bVar17 = **(longlong **)(param_1 + 0x2a8) != param_2;
        lVar13 = 0;
        iVar5 = 0;
        do {
          iVar15 = iVar5 + 1;
          lVar13 = lVar13 + 1;
          if (lVar13 < lVar11) {
            plVar10 = (longlong *)(*(longlong *)(param_1 + 0x2a8) + lVar13 * 8);
            do {
              if (bVar17 != (*plVar10 != param_2)) break;
              iVar15 = iVar15 + 1;
              lVar13 = lVar13 + 1;
              plVar10 = plVar10 + 1;
            } while (lVar13 < lVar11);
          }
          if (bVar17 != false) {
            if (iVar16 != iVar5) {
              func_0x0001443f745a(*(longlong *)(param_1 + 0x2a8) + (longlong)iVar16 * 8,
                                  *(longlong *)(param_1 + 0x2a8) + (longlong)iVar5 * 8,
                                  (longlong)(iVar15 - iVar5) << 3);
              iVar16 = (int)plStackX_20;
            }
            iVar16 = iVar16 + (iVar15 - iVar5);
            plStackX_20 = (longlong *)CONCAT44(plStackX_20._4_4_,iVar16);
          }
          bVar17 = (bool)(bVar17 ^ 1);
          iVar5 = iVar15;
        } while (lVar13 < lVar11);
        *(int *)(param_1 + 0x2b0) = iVar16;
      }
    }
    if (*(int *)(param_1 + 0x2b0) != 0) {
      return;
    }
    *(undefined4 *)(param_1 + 0x188) = 0;
    lStack_a0 = 0;
    uStack_98 = 0;
    FUN_140813ba0(&lStack_a0,0x2a);
    iVar5 = (int)uStack_98 + 0x2a;
    uStack_98 = CONCAT44(uStack_98._4_4_,iVar5);
    if (uStack_98._4_4_ < iVar5) {
      FUN_1408136b0(&lStack_a0);
    }
    FUN_1408b88b0(lStack_a0,0x2a,&UNK_144baf450,0x2a,0x3f);
    uStack_88 = 0x3f80000000000000;
    iStack_80 = 0;
    uStack_7c = 0x3f800000;
    uVar6 = FUN_141ca4b90(auStack_58,&lStack_a0);
    FUN_141ad3790(*(undefined8 *)(param_1 + 0x118),uVar6,&uStack_88,0);
    if (plStack_50 != (longlong *)0x0) {
      LOCK();
      plVar10 = plStack_50 + 1;
      lVar11 = *plVar10;
      *(int *)plVar10 = (int)*plVar10 + -1;
      UNLOCK();
      if ((int)lVar11 == 1) {
        (**(code **)*plStack_50)(plStack_50);
        LOCK();
        piVar1 = (int *)((longlong)plStack_50 + 0xc);
        iVar5 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar5 == 1) {
          (**(code **)(*plStack_50 + 8))(plStack_50,1);
        }
      }
    }
    if (lStack_a0 == 0) {
      return;
    }
    FUN_141ca4720();
    return;
  }
  if (*(char *)(param_1 + 0x1f8) != '2') {
    return;
  }
  bVar17 = true;
  plVar9 = *(longlong **)(*(longlong *)(param_1 + 0x118) + 0x238);
  plVar10 = plVar9 + *(int *)(*(longlong *)(param_1 + 0x118) + 0x240);
  lVar11 = 0;
  for (; plVar9 != plVar10; plVar9 = plVar9 + 1) {
    lVar13 = *plVar9;
    if (lVar13 != 0) {
      lVar7 = FUN_141aef960();
      if ((*(int *)(lVar7 + 0x38) <= *(int *)(*(longlong *)(lVar13 + 0x10) + 0x38)) &&
         (*(longlong *)
           (*(longlong *)(*(longlong *)(lVar13 + 0x10) + 0x30) +
           (longlong)*(int *)(lVar7 + 0x38) * 8) == lVar7 + 0x30)) {
        iVar5 = *(int *)(lVar13 + 0xc);
        if (iVar5 < _DAT_1461958d4) {
          uVar12 = iVar5 >> 0x1f & 0xffff;
          uVar4 = iVar5 + uVar12;
          lVar7 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar4 >> 0x10) * 8) +
                  (longlong)(int)((uVar4 & 0xffff) - uVar12) * 0x18;
        }
        else {
          lVar7 = 0;
        }
        if ((((((byte)((uint)*(undefined4 *)(lVar7 + 8) >> 0x1d) & 1) == 0) &&
             (*(char *)(lVar13 + 0x459) == '\0')) && ((*(byte *)(lVar13 + 0x22a) & 8) == 0)) &&
           (*(char *)(lVar13 + 0x5dc) == '\0')) {
          bVar17 = false;
          break;
        }
      }
    }
  }
  cVar3 = FUN_141a65c80(param_1,2);
  if (cVar3 == '\0') {
    if (((*(char *)(*(longlong *)(param_1 + 0x118) + 0x368) == '\x03') ||
        (cVar3 = FUN_141a65c80(param_1,8), cVar3 != '\0')) ||
       (cVar3 = FUN_141a65c80(param_1,9), cVar3 != '\0')) {
      if (!bVar17) {
        return;
      }
      plStack_c8 = (longlong *)0x0;
      iVar5 = 0;
      uStack_c0 = 0;
      plStack_b8 = (longlong *)0x0;
      iVar16 = 0;
      uStack_b0 = 0;
      lVar13 = *(longlong *)(param_1 + 0x118);
      plVar9 = *(longlong **)(lVar13 + 0x238);
      plVar10 = plVar9 + *(int *)(lVar13 + 0x240);
      if (plVar9 != plVar10) {
        do {
          lVar13 = *plVar9;
          if (lVar13 != 0) {
            lVar7 = FUN_141aef960();
            if ((*(int *)(lVar7 + 0x38) <= *(int *)(*(longlong *)(lVar13 + 0x10) + 0x38)) &&
               (*(longlong *)
                 (*(longlong *)(*(longlong *)(lVar13 + 0x10) + 0x30) +
                 (longlong)*(int *)(lVar7 + 0x38) * 8) == lVar7 + 0x30)) {
              iVar15 = *(int *)(lVar13 + 0xc);
              if (iVar15 < _DAT_1461958d4) {
                uVar12 = iVar15 >> 0x1f & 0xffff;
                uVar4 = iVar15 + uVar12;
                lVar7 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar4 >> 0x10) * 8) +
                        (longlong)(int)((uVar4 & 0xffff) - uVar12) * 0x18;
              }
              else {
                lVar7 = 0;
              }
              if (((*(uint *)(lVar7 + 8) >> 0x1d & 1) == 0) &&
                 ((*(byte *)(lVar13 + 0x22a) & 10) == 0)) {
                if (*(char *)(lVar13 + 0x42a) == '\x01') {
                  plVar8 = (longlong *)func_0x00014178f2a0(lVar13,&plStackX_20);
                  iVar15 = iVar5 + 1;
                  uStack_c0 = CONCAT44(uStack_c0._4_4_,iVar15);
                  if (uStack_c0._4_4_ < iVar15) {
                    FUN_1408133f0(&plStack_c8,iVar5);
                    iVar15 = (int)uStack_c0;
                  }
                  plStack_c8[iVar5] = *plVar8;
                  iVar5 = iVar15;
                }
                else if (*(char *)(lVar13 + 0x42a) == '\x02') {
                  plVar8 = (longlong *)func_0x00014178f2a0(lVar13,&puStack_a8);
                  lVar13 = (longlong)iVar16;
                  iVar15 = iVar16 + 1;
                  uStack_b0 = CONCAT44(uStack_b0._4_4_,iVar15);
                  if (uStack_b0._4_4_ < iVar15) {
                    FUN_1408133f0(&plStack_b8,iVar16);
                    iVar15 = (int)uStack_b0;
                  }
                  iVar16 = iVar15;
                  plStack_b8[lVar13] = *plVar8;
                }
              }
            }
          }
          plVar9 = plVar9 + 1;
        } while (plVar9 != plVar10);
        lVar13 = *(longlong *)(param_1 + 0x118);
      }
      plVar10 = *(longlong **)(lVar13 + 0x238);
      plVar9 = plVar10 + *(int *)(lVar13 + 0x240);
      plStackX_20 = plVar9;
      if (plVar10 != plVar9) {
        do {
          plVar2 = plStack_b8;
          plVar8 = plStack_c8;
          lVar13 = *plVar10;
          if (lVar13 != 0) {
            lVar7 = FUN_141aef960();
            if ((*(int *)(lVar7 + 0x38) <= *(int *)(*(longlong *)(lVar13 + 0x10) + 0x38)) &&
               (*(longlong *)
                 (*(longlong *)(*(longlong *)(lVar13 + 0x10) + 0x30) +
                 (longlong)*(int *)(lVar7 + 0x38) * 8) == lVar7 + 0x30)) {
              iVar15 = *(int *)(lVar13 + 0xc);
              if (iVar15 < _DAT_1461958d4) {
                uVar12 = iVar15 >> 0x1f & 0xffff;
                uVar4 = iVar15 + uVar12;
                lVar7 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar4 >> 0x10) * 8) +
                        (longlong)(int)((uVar4 & 0xffff) - uVar12) * 0x18;
              }
              else {
                lVar7 = 0;
              }
              if ((((*(uint *)(lVar7 + 8) >> 0x1d & 1) == 0) &&
                  ((*(byte *)(lVar13 + 0x22a) & 8) != 0)) && (param_3 == '\0')) {
                puStack_a8 = (undefined8 *)0x0;
                if (*(char *)(lVar13 + 0x42a) == '\x01') {
                  puStack_a8 = &uStack_78;
                  uStack_78 = 0;
                  iStack_70 = iVar5;
                  if (iVar5 == 0) {
                    uStack_6c = 0;
                  }
                  else {
                    FUN_140863300(&uStack_78,iVar5,0);
                    func_0x0001443f7454(uStack_78,plVar8,(longlong)iVar5 << 3);
                  }
                  uVar6 = func_0x0001414dc730(param_1);
                  plVar9 = (longlong *)
                           FUN_1414e2240(uVar6,auStack_68,*(undefined1 *)(lVar13 + 0x5ed),&uStack_78
                                        );
                  puVar14 = (undefined8 *)*plVar9;
                  plVar9 = plVar8 + iVar5;
                  for (; puStack_a8 = puVar14, plVar8 != plVar9; plVar8 = plVar8 + 1) {
                    if ((undefined8 *)*plVar8 == puVar14) {
                      if ((int)((longlong)plVar8 - (longlong)plStack_c8 >> 3) != -1)
                      goto LAB_1416772bc;
                      break;
                    }
                  }
                  lVar7 = (longlong)iVar5;
                  iVar15 = iVar5 + 1;
                  uStack_c0 = CONCAT44(uStack_c0._4_4_,iVar15);
                  if (uStack_c0._4_4_ < iVar15) {
                    FUN_1408133f0(&plStack_c8,iVar5);
                    iVar15 = (int)uStack_c0;
                  }
                  iVar5 = iVar15;
                  plStack_c8[lVar7] = (longlong)puVar14;
                }
                else if (*(char *)(lVar13 + 0x42a) == '\x02') {
                  puStack_a8 = &uStack_88;
                  uStack_88 = 0;
                  iStack_80 = iVar16;
                  if (iVar16 == 0) {
                    uStack_7c = 0;
                  }
                  else {
                    FUN_140863300(&uStack_88,iVar16,0);
                    func_0x0001443f7454(uStack_88,plVar2,(longlong)iVar16 << 3);
                  }
                  uVar6 = func_0x0001414dc730(param_1);
                  plVar9 = (longlong *)
                           FUN_1414e2240(uVar6,auStack_60,*(undefined1 *)(lVar13 + 0x5ed),&uStack_88
                                        );
                  puVar14 = (undefined8 *)*plVar9;
                  for (plVar9 = plStack_b8; puStack_a8 = puVar14, plVar9 != plStack_b8 + iVar16;
                      plVar9 = plVar9 + 1) {
                    if ((undefined8 *)*plVar9 == puVar14) {
                      if ((int)((longlong)plVar9 - (longlong)plStack_b8 >> 3) != -1)
                      goto LAB_1416772bc;
                      break;
                    }
                  }
                  lVar7 = (longlong)iVar16;
                  iVar15 = iVar16 + 1;
                  uStack_b0 = CONCAT44(uStack_b0._4_4_,iVar15);
                  if (uStack_b0._4_4_ < iVar15) {
                    FUN_1408133f0(&plStack_b8,iVar16);
                    iVar15 = (int)uStack_b0;
                  }
                  iVar16 = iVar15;
                  plStack_b8[lVar7] = (longlong)puVar14;
                }
                else {
                  puVar14 = (undefined8 *)0x0;
                }
LAB_1416772bc:
                FUN_1417aa070(lVar13,puVar14,1,0);
              }
            }
            plVar9 = plStackX_20;
          }
          plVar10 = plVar10 + 1;
        } while (plVar10 != plVar9);
      }
      if (plStack_b8 != (longlong *)0x0) {
        FUN_141ca4720();
      }
      if (plStack_c8 != (longlong *)0x0) {
        FUN_141ca4720(plStack_c8);
      }
    }
    else if (!bVar17) {
      return;
    }
  }
  if (*(char *)(*(longlong *)(param_1 + 0x118) + 0x368) == '\x03') {
    return;
  }
  plVar10 = (longlong *)FUN_141b237f0();
  lVar13 = plVar10[0x23];
  if (lVar13 == 0) {
    (**(code **)(*plVar10 + 0x3a0))(plVar10);
    lVar13 = plVar10[0x23];
    if (lVar13 == 0) goto LAB_141677393;
  }
  iVar5 = *(int *)(lVar13 + 0xc);
  if (iVar5 < _DAT_1461958d4) {
    uVar12 = iVar5 >> 0x1f & 0xffff;
    uVar4 = iVar5 + uVar12;
    lVar11 = *(longlong *)(_DAT_1461958c0 + (longlong)((int)uVar4 >> 0x10) * 8) +
             (longlong)(int)((uVar4 & 0xffff) - uVar12) * 0x18;
  }
  if ((*(uint *)(lVar11 + 8) >> 0x1d & 1) == 0) {
    *(undefined4 *)(param_1 + 0x188) = *(undefined4 *)(lVar13 + 0x300);
    return;
  }
LAB_141677393:
  *(undefined4 *)(param_1 + 0x188) = 5;
  return;
}

