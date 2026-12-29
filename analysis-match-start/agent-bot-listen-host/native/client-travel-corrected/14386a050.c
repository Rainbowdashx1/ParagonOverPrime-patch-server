// Entry: 14386a050
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_14386a050(longlong *param_1,undefined8 *param_2,int param_3,char param_4)

{
  undefined8 uVar1;
  undefined *puVar2;
  undefined8 uStack_18;
  undefined8 uStack_10;
  
  uVar1 = (**(code **)(*param_1 + 0x160))();
  (**(code **)(*param_1 + 0xdb8))(param_1,param_2,param_3,param_4);
  if ((param_4 == '\0') || (param_3 != 2)) {
    if (*(int *)(param_2 + 1) == 0) {
      puVar2 = &DAT_1444f7a80;
    }
    else {
      puVar2 = (undefined *)*param_2;
    }
    FUN_143a1cc10(_DAT_1462cb020,uVar1,puVar2,param_3);
  }
  else {
    uStack_18 = 0;
    uStack_10 = 0;
    FUN_143a6f090(uVar1,param_2,0,&uStack_18);
  }
  return;
}


