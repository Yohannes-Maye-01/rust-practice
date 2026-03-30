
fn main() {
    let ss:[i8;_] =[0,1,2,3,4,5,6,7];
    let arr=&ss[0..3];//using slice directly couse error ss[0..3] we have to use a pointrer
    println!("{:?}",arr);
    println!("{:?}",arr.len());
    println!("{:?}", std::mem::size_of_val(&arr));
}

// fn main() {
//     let arr :[i32;4]=[1,2,3,4];
//     println!("{:?}",arr.len());
//     println!("{:?}", std::mem::size_of_val(&arr));
// }
// fn main() {
//     let arr :[i32;100]=[1;100];
//     println!("{:?}",arr);
//     println!("{:?}",arr.len());
//     println!("{:?}", std::mem::size_of_val(&arr));
// }