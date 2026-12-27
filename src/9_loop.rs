fn main(){
    // loop

    let mut num: u32=0;
    loop{
        println!("{}",num);
        if num==3{
            break;
        }
        num+=1;
    }

    //  value returning loop
    
    let ans=loop{
        if num==3{
            break num;
        }
        num+=1;
    };
    println!("ans: {}",ans);

    // while Loop

    let mut a=1;

    while a<=5{
        println!("{}",a);
        a+=1;
    }

    //  for loop

    for i in 1..6{ // not incuding 6
        println!("i: {}",i);
    }

    for i in 1..=6 { // including 6
        println!("i is: {}", i);
    }

    // nested loop

    for i in 1..=3 {
        for j in 1..=3 {
            print!("{} ", i * j);
        }
        println!();
    }

    // Loop Labels

    'outer : for i in 1..=5{

        for j in 1..=5{
            if i * j == 4 {
            println!("Found 4 at i = {}, j = {}", i, j);
            break 'outer;
            }
    }
}

}